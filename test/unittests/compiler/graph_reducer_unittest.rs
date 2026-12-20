// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-reducer-unittest.cc, test/unittests/compiler/graph-reducer-unittest.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, GraphReducer, Reducer, Reduction};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, Operator_PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::zone::zone::ZoneObject;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_8501_712_18501, __Cr_unique_ptr_3ac8_a3ac8, __Cr_unique_ptr_a0a1_e9f3a2fc8a5ba0a1,
    __Cr_unique_ptr_e8d8_ce8d8, make_unique_1a0e, make_unique_1cb7, make_unique_202a, make_unique_2099,
    make_unique_2134, make_unique_29bd, make_unique_2f82, make_unique_3c26, make_unique_3da8, make_unique_5c56,
    make_unique_5e0b, make_unique_65a7, make_unique_6783, make_unique_6a6b, make_unique_78d4, make_unique_7dc0,
    make_unique_7e81, make_unique_93ea, make_unique_94d8, make_unique_abf3, make_unique_ce61, make_unique_f78c,
    make_unique_ff20, unique_ptr_0712, unique_ptr_1c32, unique_ptr_2606, unique_ptr_3464, unique_ptr_5384,
    unique_ptr_64b8, unique_ptr_657d, unique_ptr_673c, unique_ptr_6753, unique_ptr_6b37, unique_ptr_873a,
    unique_ptr_9024, unique_ptr_9edc, unique_ptr_a730, unique_ptr_b617, unique_ptr_c457, unique_ptr_c694,
    unique_ptr_d5d8, unique_ptr_d790, unique_ptr_e36c, unique_ptr_f004,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_Node_ptr, MakePredicateFormatterFromMatcher_48fe, MakePredicateFormatterFromMatcher_54cc,
    MakePredicateFormatterFromMatcher_618d, PredicateFormatterFromMatcher_12cf, PredicateFormatterFromMatcher_3f99,
    PredicateFormatterFromMatcher_9387, UnorderedElementsAre_Node_ptr_Node_ptr,
    UnorderedElementsAre_Node_ptr_Node_ptr_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_FunctionMocker_fn_75714, internal_FunctionMocker_fn_8182f, internal_FunctionMocker_fn_a79f7,
    internal_FunctionMocker_fn_bd149, internal_FunctionMocker_fn_ca478, internal_FunctionMocker_fn_dad0e,
    internal_MockSpec_fn_3903c, internal_MockSpec_fn_a43ec, internal_MockSpec_fn_af0de, internal_MockSpec_fn_bd40b,
    internal_TypedExpectation_fn_e2b09,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_u32_u32, CmpHelperLT_u32_u32, CmpHelperNE_Node_ptr_Node_ptr,
    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_AdvancedReducerTest, GetTypeId_GraphReducerTest, SuiteApiResolver_AdvancedReducerTest,
    SuiteApiResolver_GraphReducerTest,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    DefaultValue_Reduction, ReturnAction_Reduction, Return_Reduction, testing_OnceAction_fn_a9deb,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::{
    StrictMock_MockAdvancedReducerEditor, StrictMock_MockReducer,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Sequence, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOperator_vtable {
    pub destroy: unsafe fn(*mut TestOperator),
    pub delete: unsafe fn(*mut TestOperator),
    pub Equals: unsafe fn(*const TestOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const TestOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const TestOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static TestOperator_VTABLE: rt::Const<(rt::VTable<TestOperator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestOperator_vtable {
        destroy: TestOperator::dtor,
        delete: |p0| unsafe {
            TestOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<TestOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl TestOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        opcode: u16,
        properties: Flags_Property_u8,
        op_name: *const i8,
        value_in: usize,
        value_out: usize,
    ) {
        Operator::ctor(this as *mut Operator, opcode, properties, op_name, value_in, 0, 0, value_out, 0, 0);
        (*this).base.vptr = &raw const TestOperator_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub const kOpcodeA0: u8 = 10;

pub const kOpcodeA1: u8 = 11;

pub const kOpcodeA2: u8 = 12;

pub const kOpcodeB0: u8 = 20;

pub const kOpcodeB1: u8 = 21;

pub const kOpcodeB2: u8 = 22;

pub const kOpcodeC0: u8 = 30;

pub const kOpcodeC1: u8 = 31;

pub const kOpcodeC2: u8 = 32;

pub static kOpA0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpA0() {
    TestOperator::ctor(
        kOpA0.p(),
        kOpcodeA0 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opa1".as_ptr(),
        0,
        1,
    );
}

pub static kOpA1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpA1() {
    TestOperator::ctor(
        kOpA1.p(),
        kOpcodeA1 as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        c"opa2".as_ptr(),
        1,
        1,
    );
}

pub static kOpA2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpA2() {
    TestOperator::ctor(
        kOpA2.p(),
        kOpcodeA2 as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        c"opa3".as_ptr(),
        2,
        1,
    );
}

pub static kOpB0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpB0() {
    TestOperator::ctor(
        kOpB0.p(),
        kOpcodeB0 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opb0".as_ptr(),
        0,
        1,
    );
}

pub static kOpB1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpB1() {
    TestOperator::ctor(
        kOpB1.p(),
        kOpcodeB1 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opb1".as_ptr(),
        1,
        1,
    );
}

pub static kOpB2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpB2() {
    TestOperator::ctor(
        kOpB2.p(),
        kOpcodeB2 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opb2".as_ptr(),
        2,
        1,
    );
}

pub static kOpC0: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpC0() {
    TestOperator::ctor(
        kOpC0.p(),
        kOpcodeC0 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opc0".as_ptr(),
        0,
        1,
    );
}

pub static kOpC1: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpC1() {
    TestOperator::ctor(
        kOpC1.p(),
        kOpcodeC1 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opc1".as_ptr(),
        1,
        1,
    );
}

pub static kOpC2: rt::Global<TestOperator> = rt::Global::zeroed();

pub unsafe fn start_kOpC2() {
    TestOperator::ctor(
        kOpC2.p(),
        kOpcodeC2 as u16,
        Flags_Property_u8::new_Property(Operator::kNoWrite),
        c"opc2".as_ptr(),
        2,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockReducer {
    pub base: Reducer,
    pub gmock10_reducer_name_59: internal_FunctionMocker_fn_dad0e,
    pub gmock01_Reduce_60: internal_FunctionMocker_fn_ca478,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockReducer_vtable {
    pub destroy: unsafe fn(*mut MockReducer),
    pub delete: unsafe fn(*mut MockReducer),
    pub reducer_name: unsafe fn(*const MockReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut MockReducer),
    pub Reduce: unsafe fn(*mut MockReducer, *mut Node) -> Reduction,
}

pub static MockReducer_VTABLE: rt::Const<(rt::VTable<MockReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockReducer_vtable {
        destroy: MockReducer::dtor,
        delete: |p0| unsafe {
            MockReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: MockReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: MockReducer::Reduce,
    },
},));

impl MockReducer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Reducer) = Reducer::new();
        (*this).base.vptr = &raw const MockReducer_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_dad0e::ctor(&raw mut (*this).gmock10_reducer_name_59);
        internal_FunctionMocker_fn_ca478::ctor(&raw mut (*this).gmock01_Reduce_60);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockReducer_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_ca478::dtor(&raw mut (*this).gmock01_Reduce_60);
        internal_FunctionMocker_fn_dad0e::dtor(&raw mut (*this).gmock10_reducer_name_59);
        Reducer::dtor(this as *mut Reducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_reducer_name_59.base,
            this as *const rt::c_void,
            c"reducer_name".as_ptr(),
        );
        internal_FunctionMocker_fn_dad0e::Invoke(&raw mut (*(this as *mut Self)).gmock10_reducer_name_59)
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, gmock_a0: *mut Node) -> Reduction {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_Reduce_60.base,
            this as *const rt::c_void,
            c"Reduce".as_ptr(),
        );
        internal_FunctionMocker_fn_ca478::Invoke(&raw mut (*this).gmock01_Reduce_60, gmock_a0)
    }

    #[inline]
    pub unsafe fn gmock_Reduce(
        ret: *mut internal_MockSpec_fn_af0de,
        this: *mut Self,
        gmock_a0: *const Matcher_Node_ptr,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock01_Reduce_60.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_ca478::With(
            ret,
            &raw mut (*this).gmock01_Reduce_60,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a0)).0,
        );
    }
}

// Replaces all "A" operators with "B" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceABReducer {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceABReducer_vtable {
    pub destroy: unsafe fn(*mut InPlaceABReducer),
    pub delete: unsafe fn(*mut InPlaceABReducer),
    pub reducer_name: unsafe fn(*const InPlaceABReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut InPlaceABReducer),
    pub Reduce: unsafe fn(*mut InPlaceABReducer, *mut Node) -> Reduction,
}

pub static InPlaceABReducer_VTABLE: rt::Const<(rt::VTable<InPlaceABReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InPlaceABReducer_vtable {
        destroy: InPlaceABReducer::dtor,
        delete: |p0| unsafe {
            InPlaceABReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: InPlaceABReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: InPlaceABReducer::Reduce,
    },
},));

impl InPlaceABReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const InPlaceABReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"InPlaceABReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 71, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpB0.p() as *const Operator);
                return Reducer::Replace(node);
            }
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::InputCount(node));
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(t_6.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 75, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpB1.p() as *const Operator);
                return Reducer::Replace(node);
            }
            12 /* kOpcodeA2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::InputCount(node));
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 79, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpB2.p() as *const Operator);
                return Reducer::Replace(node);
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Replaces all "A" operators with "B" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewABReducer {
    pub base: Reducer,
    pub graph_: *mut TFGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewABReducer_vtable {
    pub destroy: unsafe fn(*mut NewABReducer),
    pub delete: unsafe fn(*mut NewABReducer),
    pub reducer_name: unsafe fn(*const NewABReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut NewABReducer),
    pub Reduce: unsafe fn(*mut NewABReducer, *mut Node) -> Reduction,
}

pub static NewABReducer_VTABLE: rt::Const<(rt::VTable<NewABReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NewABReducer_vtable {
        destroy: NewABReducer::dtor,
        delete: |p0| unsafe {
            NewABReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: NewABReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: NewABReducer::Reduce,
    },
},));

impl NewABReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph_: graph };
        this.base.vptr = &raw const NewABReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"NewABReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 98, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                return Reducer::Replace(TFGraph::NewNode((*this).graph_, kOpB0.p() as *const Operator));
            }
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::InputCount(node));
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(t_6.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 101, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                return Reducer::Replace(TFGraph::NewNode_Node_ptr((*this).graph_, kOpB1.p() as *const Operator, Node::InputAt(node, 0)));
            }
            12 /* kOpcodeA2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::InputCount(node));
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 104, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                return Reducer::Replace(TFGraph::NewNode_Node_ptr_Node_ptr((*this).graph_, kOpB2.p() as *const Operator, Node::InputAt(node, 0), Node::InputAt(node, 1)));
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Wraps all "kOpA0" nodes in "kOpB1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A0Wrapper {
    pub base: Reducer,
    pub graph_: *mut TFGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct A0Wrapper_vtable {
    pub destroy: unsafe fn(*mut A0Wrapper),
    pub delete: unsafe fn(*mut A0Wrapper),
    pub reducer_name: unsafe fn(*const A0Wrapper) -> *const i8,
    pub Finalize: unsafe fn(*mut A0Wrapper),
    pub Reduce: unsafe fn(*mut A0Wrapper, *mut Node) -> Reduction,
}

pub static A0Wrapper_VTABLE: rt::Const<(rt::VTable<A0Wrapper_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: A0Wrapper_vtable {
        destroy: A0Wrapper::dtor,
        delete: |p0| unsafe {
            A0Wrapper::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: A0Wrapper::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: A0Wrapper::Reduce,
    },
},));

impl A0Wrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph_: graph };
        this.base.vptr = &raw const A0Wrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"A0Wrapper".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            10 /* kOpcodeA0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 126, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                return Reducer::Replace(TFGraph::NewNode_Node_ptr((*this).graph_, kOpB1.p() as *const Operator, node));
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Wraps all "kOpB0" nodes in two "kOpC1" operators by allocating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B0Wrapper {
    pub base: Reducer,
    pub graph_: *mut TFGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct B0Wrapper_vtable {
    pub destroy: unsafe fn(*mut B0Wrapper),
    pub delete: unsafe fn(*mut B0Wrapper),
    pub reducer_name: unsafe fn(*const B0Wrapper) -> *const i8,
    pub Finalize: unsafe fn(*mut B0Wrapper),
    pub Reduce: unsafe fn(*mut B0Wrapper, *mut Node) -> Reduction,
}

pub static B0Wrapper_VTABLE: rt::Const<(rt::VTable<B0Wrapper_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: B0Wrapper_vtable {
        destroy: B0Wrapper::dtor,
        delete: |p0| unsafe {
            B0Wrapper::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: B0Wrapper::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: B0Wrapper::Reduce,
    },
},));

impl B0Wrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn new(graph: *mut TFGraph) -> Self {
        let mut this = Self { base: Reducer::new(), graph_: graph };
        this.base.vptr = &raw const B0Wrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"B0Wrapper".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            20 /* kOpcodeB0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 147, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                return Reducer::Replace(TFGraph::NewNode_Node_ptr((*this).graph_, kOpC1.p() as *const Operator, TFGraph::NewNode_Node_ptr((*this).graph_, kOpC1.p() as *const Operator, node)));
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Replaces all "kOpA1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct A1Forwarder {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct A1Forwarder_vtable {
    pub destroy: unsafe fn(*mut A1Forwarder),
    pub delete: unsafe fn(*mut A1Forwarder),
    pub reducer_name: unsafe fn(*const A1Forwarder) -> *const i8,
    pub Finalize: unsafe fn(*mut A1Forwarder),
    pub Reduce: unsafe fn(*mut A1Forwarder, *mut Node) -> Reduction,
}

pub static A1Forwarder_VTABLE: rt::Const<(rt::VTable<A1Forwarder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: A1Forwarder_vtable {
        destroy: A1Forwarder::dtor,
        delete: |p0| unsafe {
            A1Forwarder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: A1Forwarder::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: A1Forwarder::Reduce,
    },
},));

impl A1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const A1Forwarder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"A1Forwarder".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            11 /* kOpcodeA1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 165, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                return Reducer::Replace(Node::InputAt(node, 0));
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Replaces all "kOpB1" nodes with the first input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct B1Forwarder {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct B1Forwarder_vtable {
    pub destroy: unsafe fn(*mut B1Forwarder),
    pub delete: unsafe fn(*mut B1Forwarder),
    pub reducer_name: unsafe fn(*const B1Forwarder) -> *const i8,
    pub Finalize: unsafe fn(*mut B1Forwarder),
    pub Reduce: unsafe fn(*mut B1Forwarder, *mut Node) -> Reduction,
}

pub static B1Forwarder_VTABLE: rt::Const<(rt::VTable<B1Forwarder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: B1Forwarder_vtable {
        destroy: B1Forwarder::dtor,
        delete: |p0| unsafe {
            B1Forwarder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: B1Forwarder::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: B1Forwarder::Reduce,
    },
},));

impl B1Forwarder {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const B1Forwarder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"B1Forwarder".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            21 /* kOpcodeB1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 180, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                return Reducer::Replace(Node::InputAt(node, 0));
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Replaces all "B" operators with "C" operators without creating new nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceBCReducer {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InPlaceBCReducer_vtable {
    pub destroy: unsafe fn(*mut InPlaceBCReducer),
    pub delete: unsafe fn(*mut InPlaceBCReducer),
    pub reducer_name: unsafe fn(*const InPlaceBCReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut InPlaceBCReducer),
    pub Reduce: unsafe fn(*mut InPlaceBCReducer, *mut Node) -> Reduction,
}

pub static InPlaceBCReducer_VTABLE: rt::Const<(rt::VTable<InPlaceBCReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InPlaceBCReducer_vtable {
        destroy: InPlaceBCReducer::dtor,
        delete: |p0| unsafe {
            InPlaceBCReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: InPlaceBCReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: InPlaceBCReducer::Reduce,
    },
},));

impl InPlaceBCReducer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const InPlaceBCReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"InPlaceBCReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            20 /* kOpcodeB0 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"node->InputCount()".as_ptr(), &0, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 195, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpC0.p() as *const Operator);
                return Reducer::Replace(node);
            }
            21 /* kOpcodeB1 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"1".as_ptr(), c"node->InputCount()".as_ptr(), &1, &Node::InputCount(node));
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(t_6.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 199, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpC1.p() as *const Operator);
                return Reducer::Replace(node);
            }
            22 /* kOpcodeB2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::InputCount(node));
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(t_9.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 203, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                NodeProperties::ChangeOp(node, kOpC2.p() as *const Operator);
                return Reducer::Replace(node);
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

// Swaps the inputs to "kOp2A" and "kOp2B" nodes based on ids.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AB2Sorter {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AB2Sorter_vtable {
    pub destroy: unsafe fn(*mut AB2Sorter),
    pub delete: unsafe fn(*mut AB2Sorter),
    pub reducer_name: unsafe fn(*const AB2Sorter) -> *const i8,
    pub Finalize: unsafe fn(*mut AB2Sorter),
    pub Reduce: unsafe fn(*mut AB2Sorter, *mut Node) -> Reduction,
}

pub static AB2Sorter_VTABLE: rt::Const<(rt::VTable<AB2Sorter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AB2Sorter_vtable {
        destroy: AB2Sorter::dtor,
        delete: |p0| unsafe {
            AB2Sorter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AB2Sorter::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: AB2Sorter::Reduce,
    },
},));

impl AB2Sorter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Reducer::new() };
        this.base.vptr = &raw const AB2Sorter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"AB2Sorter".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Operator::opcode(Node::op(node)) {
            12 /* kOpcodeA2 */ | 22 /* kOpcodeB2 */ => {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"2".as_ptr(), c"node->InputCount()".as_ptr(), &2, &Node::InputCount(node));
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(t_3.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(), 220, AssertionResult::failure_message(&raw const gtest_ar));
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                let x = Node::InputAt(node, 0);
                let y = Node::InputAt(node, 1);
                if Node::id(x) > Node::id(y) {
                    Node::ReplaceInput(node, 0, y);
                    Node::ReplaceInput(node, 1, x);
                    return Reducer::Replace(node);
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest {
    pub base: TestWithZone,
    pub graph_: TFGraph,
    pub tick_counter_: TickCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest),
    pub delete: unsafe fn(*mut AdvancedReducerTest),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest),
    pub Setup: unsafe fn(*mut AdvancedReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTest_vtable {
            destroy: AdvancedReducerTest::dtor,
            delete: |p0| unsafe {
                AdvancedReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AdvancedReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const AdvancedReducerTest_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::ctor(&raw mut (*this).graph_, TestWithZone::zone(this as *mut TestWithZone));
        (*this).tick_counter_ = TickCounter::new();
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph_ }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Replace_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Replace_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_Replace_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_Replace_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_Replace_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_Replace_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_Replace_Test),
    pub Setup: unsafe fn(*mut AdvancedReducerTest_Replace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_Replace_Test_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTest_Replace_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTest_Replace_Test_vtable {
            destroy: AdvancedReducerTest_Replace_Test::dtor,
            delete: |p0| unsafe {
                AdvancedReducerTest_Replace_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AdvancedReducerTest_Replace_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AdvancedReducerTest_Replace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_Replace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(e, StrictMock_MockAdvancedReducerEditor);
        StrictMock_MockAdvancedReducerEditor::ctor(e);
        let _e = rt::guard(e);
        let mut r = AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::new(e as *mut AdvancedReducer_Editor);
        let node0 = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kOpA0.p() as *const Operator,
        );
        let node1 = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kOpA1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_3, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_bd40b);
            MockAdvancedReducerEditor::gmock_Replace(
                t_1.p(),
                e as *mut MockAdvancedReducerEditor,
                {
                    Matcher_Node_ptr::ctor(t_2.p(), node0);
                    t_2.live()
                },
                {
                    Matcher_Node_ptr::ctor(t_3.p(), node0);
                    t_3.live()
                },
            );
            internal_MockSpec_fn_bd40b::InternalExpectedAt(
                internal_MockSpec_fn_bd40b::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                263,
                c"e".as_ptr(),
                c"Replace(node0, node0)".as_ptr(),
            )
        };
        {
            rt::temp!(t_6, Matcher_Node_ptr);
            rt::temp!(t_7, Matcher_Node_ptr);
            rt::temp!(t_5, internal_MockSpec_fn_bd40b);
            MockAdvancedReducerEditor::gmock_Replace(
                t_5.p(),
                e as *mut MockAdvancedReducerEditor,
                {
                    Matcher_Node_ptr::ctor(t_6.p(), node1);
                    t_6.live()
                },
                {
                    Matcher_Node_ptr::ctor(t_7.p(), node1);
                    t_7.live()
                },
            );
            internal_MockSpec_fn_bd40b::InternalExpectedAt(
                internal_MockSpec_fn_bd40b::call(
                    t_5.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                264,
                c"e".as_ptr(),
                c"Replace(node1, node1)".as_ptr(),
            )
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::Reduce(&raw mut r, node0).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        265,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node0).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::Reduce(&raw mut r, node1).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        266,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_Replace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_Replace_Test_test_info_() {
    *AdvancedReducerTest_Replace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9024);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Replace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_9024::release({
                *t_4.p() = make_unique_1cb7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_Replace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Replace_Test_TestBody_DummyReducer {
    pub base: AdvancedReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Replace_Test_TestBody_DummyReducer_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_Replace_Test_TestBody_DummyReducer),
    pub delete: unsafe fn(*mut AdvancedReducerTest_Replace_Test_TestBody_DummyReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducerTest_Replace_Test_TestBody_DummyReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducerTest_Replace_Test_TestBody_DummyReducer),
    pub Reduce: unsafe fn(*mut AdvancedReducerTest_Replace_Test_TestBody_DummyReducer, *mut Node) -> Reduction,
}

pub static AdvancedReducerTest_Replace_Test_TestBody_DummyReducer_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_Replace_Test_TestBody_DummyReducer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_Replace_Test_TestBody_DummyReducer_vtable {
        destroy: AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: AdvancedReducerTest_Replace_Test_TestBody_DummyReducer::Reduce,
    },
},));

impl AdvancedReducerTest_Replace_Test_TestBody_DummyReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr =
            &raw const AdvancedReducerTest_Replace_Test_TestBody_DummyReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DummyReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, node, node);
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Revisit_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Revisit_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_Revisit_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_Revisit_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_Revisit_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_Revisit_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_Revisit_Test),
    pub Setup: unsafe fn(*mut AdvancedReducerTest_Revisit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_Revisit_Test_VTABLE: rt::Const<(rt::VTable<AdvancedReducerTest_Revisit_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducerTest_Revisit_Test_vtable {
            destroy: AdvancedReducerTest_Revisit_Test::dtor,
            delete: |p0| unsafe {
                AdvancedReducerTest_Revisit_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AdvancedReducerTest_Revisit_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AdvancedReducerTest_Revisit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_Revisit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(e, StrictMock_MockAdvancedReducerEditor);
        StrictMock_MockAdvancedReducerEditor::ctor(e);
        let _e = rt::guard(e);
        let mut r = AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::new(e as *mut AdvancedReducer_Editor);
        let node0 = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kOpA0.p() as *const Operator,
        );
        let node1 = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kOpA1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_3903c);
            MockAdvancedReducerEditor::gmock_Revisit(t_1.p(), e as *mut MockAdvancedReducerEditor, {
                Matcher_Node_ptr::ctor(t_2.p(), node0);
                t_2.live()
            });
            internal_MockSpec_fn_3903c::InternalExpectedAt(
                internal_MockSpec_fn_3903c::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                283,
                c"e".as_ptr(),
                c"Revisit(node0)".as_ptr(),
            )
        };
        {
            rt::temp!(t_5, Matcher_Node_ptr);
            rt::temp!(t_4, internal_MockSpec_fn_3903c);
            MockAdvancedReducerEditor::gmock_Revisit(t_4.p(), e as *mut MockAdvancedReducerEditor, {
                Matcher_Node_ptr::ctor(t_5.p(), node1);
                t_5.live()
            });
            internal_MockSpec_fn_3903c::InternalExpectedAt(
                internal_MockSpec_fn_3903c::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                284,
                c"e".as_ptr(),
                c"Revisit(node1)".as_ptr(),
            )
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::Reduce(&raw mut r, node0).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        285,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node0).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::Reduce(&raw mut r, node1).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        286,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Reduce(node1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_Revisit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_Revisit_Test_test_info_() {
    *AdvancedReducerTest_Revisit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64b8);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Revisit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_64b8::release({
                *t_4.p() = make_unique_5e0b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_Revisit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer {
    pub base: AdvancedReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer),
    pub delete: unsafe fn(*mut AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer),
    pub Reduce: unsafe fn(*mut AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer, *mut Node) -> Reduction,
}

pub static AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer_vtable {
        destroy: AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer::Reduce,
    },
},));

impl AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr =
            &raw const AdvancedReducerTest_Revisit_Test_TestBody_DummyReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"DummyReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::Revisit(this as *mut AdvancedReducer, node);
        Reducer::NoChange()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceWithValueReducer {
    pub base: AdvancedReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceWithValueReducer_vtable {
    pub destroy: unsafe fn(*mut ReplaceWithValueReducer),
    pub delete: unsafe fn(*mut ReplaceWithValueReducer),
    pub reducer_name: unsafe fn(*const ReplaceWithValueReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut ReplaceWithValueReducer),
    pub Reduce: unsafe fn(*mut ReplaceWithValueReducer, *mut Node) -> Reduction,
}

pub static ReplaceWithValueReducer_VTABLE: rt::Const<(rt::VTable<ReplaceWithValueReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReplaceWithValueReducer_vtable {
            destroy: ReplaceWithValueReducer::dtor,
            delete: |p0| unsafe {
                ReplaceWithValueReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: ReplaceWithValueReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: ReplaceWithValueReducer::Reduce,
        },
    },));

impl ReplaceWithValueReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor) };
        this.base.base.vptr = &raw const ReplaceWithValueReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"ReplaceWithValueReducer".as_ptr() }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction { Reducer::NoChange() }
}

pub static kMockOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockOperator() {
    Operator::ctor(
        kMockOperator.start(),
        IrOpcode::kDead as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        c"MockOperator".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kMockOpEffect: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockOpEffect() {
    Operator::ctor(
        kMockOpEffect.start(),
        IrOpcode::kDead as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        c"MockOpEffect".as_ptr(),
        0,
        1,
        0,
        1,
        1,
        0,
    );
}

pub static kMockOpControl: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockOpControl() {
    Operator::ctor(
        kMockOpControl.start(),
        IrOpcode::kDead as u16,
        Flags_Property_u8::new_Property(Operator::kNoProperties),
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
pub struct AdvancedReducerTest_ReplaceWithValue_ValueUse_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test),
    pub Setup:
        unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ValueUse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_vtable {
        destroy: AdvancedReducerTest_ReplaceWithValue_ValueUse_Test::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_ReplaceWithValue_ValueUse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AdvancedReducerTest_ReplaceWithValue_ValueUse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AdvancedReducerTest_ReplaceWithValue_ValueUse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut common = rt::room!(CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(&raw mut common, TestWithZone::zone(this as *mut TestWithZone));
        let node = TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        let start = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Start(&raw mut common, 1),
        );
        let zero = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Int32Constant(&raw mut common, 0),
        );
        let use_value = TFGraph::NewNode_Node_ptr_7d0a(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Return(&raw mut common, 1),
            zero,
            node,
            start,
            start,
        );
        let replacement =
            TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            std::ptr::null_mut::<TickCounter>(),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducer_Editor);
        AdvancedReducer::ReplaceWithValue(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"replacement".as_ptr(),
                c"use_value->InputAt(1)".as_ptr(),
                &raw const replacement,
                &Node::InputAt(use_value, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"replacement->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(replacement),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_48fe(ElementsAre_Node_ptr(use_value)),
                c"replacement->uses()".as_ptr(),
                &Node::uses(replacement),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_test_info_() {
    *AdvancedReducerTest_ReplaceWithValue_ValueUse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3464);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceWithValue_ValueUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                311,
            ),
            unique_ptr_3464::release({
                *t_4.p() = make_unique_2134();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_ReplaceWithValue_ValueUse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_EffectUse_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test),
    pub Setup:
        unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_EffectUse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_vtable {
        destroy: AdvancedReducerTest_ReplaceWithValue_EffectUse_Test::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_ReplaceWithValue_EffectUse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AdvancedReducerTest_ReplaceWithValue_EffectUse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AdvancedReducerTest_ReplaceWithValue_EffectUse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut common = rt::room!(CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(&raw mut common, TestWithZone::zone(this as *mut TestWithZone));
        let start = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Start(&raw mut common, 1),
        );
        let node = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kMockOpEffect.p(),
            start,
        );
        let use_control = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Merge(&raw mut common, 1),
            start,
        );
        let use_effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::EffectPhi(&raw mut common, 1),
            node,
            use_control,
        );
        let replacement =
            TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            std::ptr::null_mut::<TickCounter>(),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducer_Editor);
        AdvancedReducer::ReplaceWithValue(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_effect->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::InputAt(use_effect, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"start->UseCount()".as_ptr(),
                &3,
                &Node::UseCount(start),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(replacement),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_12cf::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_54cc(UnorderedElementsAre_Node_ptr_Node_ptr_Node_ptr(
                    use_effect,
                    use_control,
                    node,
                )),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_test_info_() {
    *AdvancedReducerTest_ReplaceWithValue_EffectUse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_657d);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceWithValue_EffectUse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                328,
            ),
            unique_ptr_657d::release({
                *t_4.p() = make_unique_ff20();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_ReplaceWithValue_EffectUse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test),
    pub Setup: unsafe fn(
        *mut AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_vtable {
        destroy: AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut common = rt::room!(CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(&raw mut common, TestWithZone::zone(this as *mut TestWithZone));
        let start = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Start(&raw mut common, 1),
        );
        let node = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kMockOpControl.p(),
            start,
        );
        let success = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::IfSuccess(&raw mut common),
            node,
        );
        let use_control = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Merge(&raw mut common, 1),
            success,
        );
        let replacement =
            TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            std::ptr::null_mut::<TickCounter>(),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducer_Editor);
        AdvancedReducer::ReplaceWithValue(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::InputAt(use_control, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::UseCount(start),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(replacement),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_9387::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_618d(UnorderedElementsAre_Node_ptr_Node_ptr(use_control, node)),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_test_info_() {
    *AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b37);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceWithValue_ControlUse1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_6b37::release({
                *t_4.p() = make_unique_6783();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_ReplaceWithValue_ControlUse1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test),
    pub Setup: unsafe fn(
        *mut AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_vtable {
        destroy: AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut common = rt::room!(CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(&raw mut common, TestWithZone::zone(this as *mut TestWithZone));
        let start = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Start(&raw mut common, 1),
        );
        let effect = TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        let dead = TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        let node = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kMockOpControl.p(),
            start,
        );
        let success = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::IfSuccess(&raw mut common),
            node,
        );
        let exception = TFGraph::NewNode_Node_ptr_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::IfException(&raw mut common),
            effect,
            node,
        );
        let use_control = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Merge(&raw mut common, 1),
            success,
        );
        let replacement =
            TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            AdvancedReducerTest::tick_counter(this as *mut AdvancedReducerTest),
            std::ptr::null_mut::<JSHeapBroker>(),
            dead,
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducer_Editor);
        AdvancedReducer::ReplaceWithValue(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::InputAt(use_control, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"dead".as_ptr(),
                c"exception->InputAt(1)".as_ptr(),
                &raw const dead,
                &Node::InputAt(exception, 1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::UseCount(start),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"dead->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(dead),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(replacement),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_9387::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_618d(UnorderedElementsAre_Node_ptr_Node_ptr(use_control, node)),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_48fe(ElementsAre_Node_ptr(exception)),
                c"dead->uses()".as_ptr(),
                &Node::uses(dead),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_test_info_() {
    *AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e36c);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceWithValue_ControlUse2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                365,
            ),
            unique_ptr_e36c::release({
                *t_4.p() = make_unique_2099();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_ReplaceWithValue_ControlUse2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test {
    pub base: AdvancedReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test),
    pub delete: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test),
    pub SetUp: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test),
    pub TearDown: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test),
    pub TestBody: unsafe fn(*mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test),
    pub Setup: unsafe fn(
        *mut AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_vtable {
        destroy: AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test::dtor,
        delete: |p0| unsafe {
            AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AdvancedReducerTest::ctor(this as *mut AdvancedReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut common = rt::room!(CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(&raw mut common, TestWithZone::zone(this as *mut TestWithZone));
        let start = TFGraph::NewNode(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Start(&raw mut common, 1),
        );
        let effect = TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        let dead = TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        let node = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            kMockOpControl.p(),
            start,
        );
        let success = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::IfSuccess(&raw mut common),
            node,
        );
        let exception = TFGraph::NewNode_Node_ptr_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::IfException(&raw mut common),
            effect,
            node,
        );
        let use_control = TFGraph::NewNode_Node_ptr(
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            CommonOperatorBuilder::Merge(&raw mut common, 1),
            success,
        );
        let replacement =
            TFGraph::NewNode(AdvancedReducerTest::graph(this as *mut AdvancedReducerTest), kMockOperator.p());
        rt::large!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            AdvancedReducerTest::graph(this as *mut AdvancedReducerTest),
            AdvancedReducerTest::tick_counter(this as *mut AdvancedReducerTest),
            std::ptr::null_mut::<JSHeapBroker>(),
            dead,
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        let mut r = ReplaceWithValueReducer::new(graph_reducer as *mut AdvancedReducer_Editor);
        AdvancedReducer::ReplaceWithValue(
            &raw mut r.base,
            node,
            replacement,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"use_control->InputAt(0)".as_ptr(),
                &raw const start,
                &Node::InputAt(use_control, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"dead".as_ptr(),
                c"exception->InputAt(1)".as_ptr(),
                &raw const dead,
                &Node::InputAt(exception, 1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        403,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"start->UseCount()".as_ptr(),
                &2,
                &Node::UseCount(start),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"dead->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(dead),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        406,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"replacement->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(replacement),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_9387::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_618d(UnorderedElementsAre_Node_ptr_Node_ptr(use_control, node)),
                c"start->uses()".as_ptr(),
                &Node::uses(start),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::call_Uses(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_48fe(ElementsAre_Node_ptr(exception)),
                c"dead->uses()".as_ptr(),
                &Node::uses(dead),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_test_info_() {
    *AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c694);
        string::ctor_0(t_1.p(), c"AdvancedReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceWithValue_ControlUse3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_AdvancedReducerTest(),
            SuiteApiResolver_AdvancedReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver_AdvancedReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_c694::release({
                *t_4.p() = make_unique_5c56();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AdvancedReducerTest_ReplaceWithValue_ControlUse3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducerTest::dtor(this as *mut AdvancedReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest {
    pub base: TestWithZone,
    pub graph_: TFGraph,
    pub tick_counter_: TickCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest),
    pub delete: unsafe fn(*mut GraphReducerTest),
    pub SetUp: unsafe fn(*mut GraphReducerTest),
    pub TearDown: unsafe fn(*mut GraphReducerTest),
    pub TestBody: unsafe fn(*mut GraphReducerTest),
    pub Setup: unsafe fn(*mut GraphReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_vtable {
        destroy: GraphReducerTest::dtor,
        delete: |p0| unsafe {
            GraphReducerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const GraphReducerTest_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::ctor(&raw mut (*this).graph_, TestWithZone::zone(this as *mut TestWithZone));
        (*this).tick_counter_ = TickCounter::new();
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() { DefaultValue_Reduction::Set(Reducer::NoChange()); }

    #[inline]
    pub unsafe fn TearDownTestSuite() { DefaultValue_Reduction::Clear(); }

    #[inline]
    pub unsafe fn ReduceNode(this: *mut Self, node: *mut Node, r: *mut Reducer) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r);
        GraphReducer::ReduceNode(reducer, node);
    }

    #[inline]
    pub unsafe fn ReduceNode_Node_ptr_Reducer_ptr_Reducer_ptr(
        this: *mut Self,
        node: *mut Node,
        r1: *mut Reducer,
        r2: *mut Reducer,
    ) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r1);
        GraphReducer::AddReducer(reducer, r2);
        GraphReducer::ReduceNode(reducer, node);
    }

    #[inline]
    pub unsafe fn ReduceNode_Node_ptr_Reducer_ptr_Reducer_ptr_Reducer_ptr(
        this: *mut Self,
        node: *mut Node,
        r1: *mut Reducer,
        r2: *mut Reducer,
        r3: *mut Reducer,
    ) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r1);
        GraphReducer::AddReducer(reducer, r2);
        GraphReducer::AddReducer(reducer, r3);
        GraphReducer::ReduceNode(reducer, node);
    }

    #[inline]
    pub unsafe fn ReduceGraph(this: *mut Self, r1: *mut Reducer) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r1);
        GraphReducer::ReduceGraph(reducer);
    }

    #[inline]
    pub unsafe fn ReduceGraph_Reducer_ptr_Reducer_ptr(this: *mut Self, r1: *mut Reducer, r2: *mut Reducer) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r1);
        GraphReducer::AddReducer(reducer, r2);
        GraphReducer::ReduceGraph(reducer);
    }

    #[inline]
    pub unsafe fn ReduceGraph_Reducer_ptr_Reducer_ptr_Reducer_ptr(
        this: *mut Self,
        r1: *mut Reducer,
        r2: *mut Reducer,
        r3: *mut Reducer,
    ) {
        rt::large!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            TestWithZone::zone(this as *mut TestWithZone),
            Self::graph(this),
            Self::tick_counter(this),
            std::ptr::null_mut::<JSHeapBroker>(),
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _reducer = rt::guard(reducer);
        GraphReducer::AddReducer(reducer, r1);
        GraphReducer::AddReducer(reducer, r2);
        GraphReducer::AddReducer(reducer, r3);
        GraphReducer::ReduceGraph(reducer);
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph_ }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_NodeIsDeadAfterReplace_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_NodeIsDeadAfterReplace_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_NodeIsDeadAfterReplace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_NodeIsDeadAfterReplace_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_NodeIsDeadAfterReplace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_NodeIsDeadAfterReplace_Test_vtable {
        destroy: GraphReducerTest_NodeIsDeadAfterReplace_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_NodeIsDeadAfterReplace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_NodeIsDeadAfterReplace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_NodeIsDeadAfterReplace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_NodeIsDeadAfterReplace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(r, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r);
        let _r = rt::guard(r);
        let node0 =
            TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let node1 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            node0,
        );
        let node2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            node0,
        );
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            let mut t_5 = rt::room!(ReturnAction_Reduction);
            rt::large_temp!(t_4, testing_OnceAction_fn_a9deb);
            MockReducer::gmock_Reduce(t_1.p(), r as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_2.p(), node0);
                t_2.live()
            });
            internal_TypedExpectation_fn_e2b09::WillOnce(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_1.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    484,
                    c"r".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                {
                    ReturnAction_Reduction::to_OnceAction_fn_Reduction_Node_ptr_void(t_4.p(), {
                        t_5 = Return_Reduction(Reducer::NoChange());
                        &raw mut t_5
                    });
                    t_4.live()
                },
            )
        };
        {
            rt::temp!(t_7, Matcher_Node_ptr);
            rt::temp!(t_6, internal_MockSpec_fn_af0de);
            let mut t_10 = rt::room!(ReturnAction_Reduction);
            rt::large_temp!(t_9, testing_OnceAction_fn_a9deb);
            MockReducer::gmock_Reduce(t_6.p(), r as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_7.p(), node1);
                t_7.live()
            });
            internal_TypedExpectation_fn_e2b09::WillOnce(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_6.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    485,
                    c"r".as_ptr(),
                    c"Reduce(node1)".as_ptr(),
                ),
                {
                    ReturnAction_Reduction::to_OnceAction_fn_Reduction_Node_ptr_void(t_9.p(), {
                        t_10 = Return_Reduction(Reducer::Replace(node2));
                        &raw mut t_10
                    });
                    t_9.live()
                },
            )
        };
        GraphReducerTest::ReduceNode(this as *mut GraphReducerTest, node1, r as *mut Reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::IsDead(node0)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        487,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node0->IsDead()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::IsDead(node1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        488,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node1->IsDead()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::IsDead(node2)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            __size_: 55,
                        },
                        489,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node2->IsDead()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static GraphReducerTest_NodeIsDeadAfterReplace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_NodeIsDeadAfterReplace_Test_test_info_() {
    *GraphReducerTest_NodeIsDeadAfterReplace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3ac8_a3ac8);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeIsDeadAfterReplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                479,
            ),
            __Cr_unique_ptr_3ac8_a3ac8::release({
                *t_4.p() = make_unique_1a0e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_NodeIsDeadAfterReplace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceOnceForEveryReducer_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceOnceForEveryReducer_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test),
    pub Setup:
        unsafe fn(*mut GraphReducerTest_ReduceOnceForEveryReducer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceOnceForEveryReducer_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceOnceForEveryReducer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceOnceForEveryReducer_Test_vtable {
        destroy: GraphReducerTest_ReduceOnceForEveryReducer_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceOnceForEveryReducer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceOnceForEveryReducer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceOnceForEveryReducer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceOnceForEveryReducer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(r1, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r1);
        let _r1 = rt::guard(r1);
        rt::large!(r2, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r2);
        let _r2 = rt::guard(r2);
        let node0 =
            TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_1.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_2.p(), node0);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                496,
                c"r1".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            )
        };
        {
            rt::temp!(t_5, Matcher_Node_ptr);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_4.p(), r2 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_5.p(), node0);
                t_5.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                497,
                c"r2".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            )
        };
        GraphReducerTest::ReduceNode_Node_ptr_Reducer_ptr_Reducer_ptr(
            this as *mut GraphReducerTest,
            node0,
            r1 as *mut Reducer,
            r2 as *mut Reducer,
        );
    }
}

pub static GraphReducerTest_ReduceOnceForEveryReducer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceOnceForEveryReducer_Test_test_info_() {
    *GraphReducerTest_ReduceOnceForEveryReducer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e8d8_ce8d8);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceOnceForEveryReducer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                493,
            ),
            __Cr_unique_ptr_e8d8_ce8d8::release({
                *t_4.p() = make_unique_abf3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceOnceForEveryReducer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceAgainAfterChanged_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceAgainAfterChanged_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceAgainAfterChanged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceAgainAfterChanged_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceAgainAfterChanged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceAgainAfterChanged_Test_vtable {
        destroy: GraphReducerTest_ReduceAgainAfterChanged_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceAgainAfterChanged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceAgainAfterChanged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceAgainAfterChanged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceAgainAfterChanged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut s1 = Sequence::new();
        let _s1 = rt::guard(&raw mut s1);
        let mut s2 = Sequence::new();
        let _s2 = rt::guard(&raw mut s2);
        let mut s3 = Sequence::new();
        let _s3 = rt::guard(&raw mut s3);
        rt::large!(r1, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r1);
        let _r1 = rt::guard(r1);
        rt::large!(r2, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r2);
        let _r2 = rt::guard(r2);
        rt::large!(r3, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r3);
        let _r3 = rt::guard(r3);
        let node0 =
            TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_1.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_2.p(), node0);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                506,
                c"r1".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            )
        };
        {
            rt::temp!(t_5, Matcher_Node_ptr);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_4.p(), r2 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_5.p(), node0);
                t_5.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                507,
                c"r2".as_ptr(),
                c"Reduce(node0)".as_ptr(),
            )
        };
        {
            rt::temp!(t_8, Matcher_Node_ptr);
            rt::temp!(t_7, internal_MockSpec_fn_af0de);
            let mut t_11 = rt::room!(ReturnAction_Reduction);
            rt::large_temp!(t_10, testing_OnceAction_fn_a9deb);
            MockReducer::gmock_Reduce(t_7.p(), r3 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_8.p(), node0);
                t_8.live()
            });
            internal_TypedExpectation_fn_e2b09::WillOnce(
                internal_TypedExpectation_fn_e2b09::InSequence_Sequence_ref_Sequence_ref_Sequence_ref(
                    internal_MockSpec_fn_af0de::InternalExpectedAt(
                        internal_MockSpec_fn_af0de::call(
                            t_7.live(),
                            WithoutMatchers::Get(),
                            std::ptr::null_mut::<rt::c_void>(),
                        ),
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
                    ReturnAction_Reduction::to_OnceAction_fn_Reduction_Node_ptr_void(t_10.p(), {
                        t_11 = Return_Reduction(Reducer::Changed(node0));
                        &raw mut t_11
                    });
                    t_10.live()
                },
            )
        };
        {
            rt::temp!(t_13, Matcher_Node_ptr);
            rt::temp!(t_12, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_12.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_13.p(), node0);
                t_13.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_12.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    510,
                    c"r1".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                &raw const s1,
            )
        };
        {
            rt::temp!(t_16, Matcher_Node_ptr);
            rt::temp!(t_15, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_15.p(), r2 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_16.p(), node0);
                t_16.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_15.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    511,
                    c"r2".as_ptr(),
                    c"Reduce(node0)".as_ptr(),
                ),
                &raw const s2,
            )
        };
        GraphReducerTest::ReduceNode_Node_ptr_Reducer_ptr_Reducer_ptr_Reducer_ptr(
            this as *mut GraphReducerTest,
            node0,
            r1 as *mut Reducer,
            r2 as *mut Reducer,
            r3 as *mut Reducer,
        );
    }
}

pub static GraphReducerTest_ReduceAgainAfterChanged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceAgainAfterChanged_Test_test_info_() {
    *GraphReducerTest_ReduceAgainAfterChanged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a730);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceAgainAfterChanged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                502,
            ),
            unique_ptr_a730::release({
                *t_4.p() = make_unique_7dc0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceAgainAfterChanged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceGraphFromEnd1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceGraphFromEnd1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceGraphFromEnd1_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceGraphFromEnd1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceGraphFromEnd1_Test_vtable {
        destroy: GraphReducerTest_ReduceGraphFromEnd1_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceGraphFromEnd1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceGraphFromEnd1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceGraphFromEnd1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceGraphFromEnd1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(r1, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r1);
        let _r1 = rt::guard(r1);
        let n = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let end = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let _s = rt::scoped(Sequence::new());
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_1.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_2.p(), n);
                t_2.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                522,
                c"r1".as_ptr(),
                c"Reduce(n)".as_ptr(),
            )
        };
        {
            rt::temp!(t_5, Matcher_Node_ptr);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_4.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_5.p(), end);
                t_5.live()
            });
            internal_MockSpec_fn_af0de::InternalExpectedAt(
                internal_MockSpec_fn_af0de::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                523,
                c"r1".as_ptr(),
                c"Reduce(end)".as_ptr(),
            )
        };
        GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, r1 as *mut Reducer);
    }
}

pub static GraphReducerTest_ReduceGraphFromEnd1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceGraphFromEnd1_Test_test_info_() {
    *GraphReducerTest_ReduceGraphFromEnd1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_873a);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceGraphFromEnd1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                516,
            ),
            unique_ptr_873a::release({
                *t_4.p() = __Cr_make_unique_8501_712_18501();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceGraphFromEnd1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceGraphFromEnd2_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceGraphFromEnd2_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceGraphFromEnd2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceGraphFromEnd2_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceGraphFromEnd2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceGraphFromEnd2_Test_vtable {
        destroy: GraphReducerTest_ReduceGraphFromEnd2_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceGraphFromEnd2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceGraphFromEnd2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceGraphFromEnd2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceGraphFromEnd2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(r1, StrictMock_MockReducer);
        StrictMock_MockReducer::ctor(r1);
        let _r1 = rt::guard(r1);
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let n2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut s1 = Sequence::new();
        let _s1 = rt::guard(&raw mut s1);
        let mut s2 = Sequence::new();
        let _s2 = rt::guard(&raw mut s2);
        {
            rt::temp!(t_2, Matcher_Node_ptr);
            rt::temp!(t_1, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_1.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_2.p(), n1);
                t_2.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence_Sequence_ref_Sequence_ref(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_1.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    536,
                    c"r1".as_ptr(),
                    c"Reduce(n1)".as_ptr(),
                ),
                &raw const s1,
                &raw const s2,
            )
        };
        {
            rt::temp!(t_5, Matcher_Node_ptr);
            rt::temp!(t_4, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_4.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_5.p(), n2);
                t_5.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_4.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    537,
                    c"r1".as_ptr(),
                    c"Reduce(n2)".as_ptr(),
                ),
                &raw const s1,
            )
        };
        {
            rt::temp!(t_8, Matcher_Node_ptr);
            rt::temp!(t_7, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_7.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_8.p(), n3);
                t_8.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_7.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    538,
                    c"r1".as_ptr(),
                    c"Reduce(n3)".as_ptr(),
                ),
                &raw const s2,
            )
        };
        {
            rt::temp!(t_11, Matcher_Node_ptr);
            rt::temp!(t_10, internal_MockSpec_fn_af0de);
            MockReducer::gmock_Reduce(t_10.p(), r1 as *mut MockReducer, {
                Matcher_Node_ptr::ctor(t_11.p(), end);
                t_11.live()
            });
            internal_TypedExpectation_fn_e2b09::InSequence_Sequence_ref_Sequence_ref(
                internal_MockSpec_fn_af0de::InternalExpectedAt(
                    internal_MockSpec_fn_af0de::call(
                        t_10.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                    539,
                    c"r1".as_ptr(),
                    c"Reduce(end)".as_ptr(),
                ),
                &raw const s1,
                &raw const s2,
            )
        };
        GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, r1 as *mut Reducer);
    }
}

pub static GraphReducerTest_ReduceGraphFromEnd2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceGraphFromEnd2_Test_test_info_() {
    *GraphReducerTest_ReduceGraphFromEnd2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a0a1_e9f3a2fc8a5ba0a1);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceGraphFromEnd2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                528,
            ),
            __Cr_unique_ptr_a0a1_e9f3a2fc8a5ba0a1::release({
                *t_4.p() = make_unique_2f82();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceGraphFromEnd2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceInPlace1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceInPlace1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceInPlace1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceInPlace1_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceInPlace1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceInPlace1_Test_vtable {
        destroy: GraphReducerTest_ReduceInPlace1_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceInPlace1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceInPlace1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceInPlace1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceInPlace1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let end = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            554,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpB0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            555,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"end->op()".as_ptr(),
                    &kOpB1.p(),
                    &Node::op(end),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            556,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(end, 0),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            557,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_ReduceInPlace1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceInPlace1_Test_test_info_() {
    *GraphReducerTest_ReduceInPlace1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2606);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceInPlace1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    544,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                544,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                544,
            ),
            unique_ptr_2606::release({
                *t_4.p() = make_unique_78d4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceInPlace1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceInPlace2_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceInPlace2_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceInPlace2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceInPlace2_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceInPlace2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceInPlace2_Test_vtable {
        destroy: GraphReducerTest_ReduceInPlace2_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceInPlace2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceInPlace2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceInPlace2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceInPlace2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let n2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        // Tests A* => B* with in-place updates.
        let mut r = InPlaceABReducer::new();
        for _ in 0..3i32 {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            574,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpB0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            575,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"n2->op()".as_ptr(),
                    &kOpB1.p(),
                    &Node::op(n2),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            576,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"n2->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(n2, 0),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            577,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"n3->op()".as_ptr(),
                    &kOpB1.p(),
                    &Node::op(n3),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            578,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"n3->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(n3, 0),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            579,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &kOpB2.p(),
                    &Node::op(end),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            580,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n2".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n2,
                    &Node::InputAt(end, 0),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            581,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n3".as_ptr(),
                    c"end->InputAt(1)".as_ptr(),
                    &raw const n3,
                    &Node::InputAt(end, 1),
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            582,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_ReduceInPlace2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceInPlace2_Test_test_info_() {
    *GraphReducerTest_ReduceInPlace2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c457);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceInPlace2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    562,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                562,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                562,
            ),
            unique_ptr_c457::release({
                *t_4.p() = make_unique_65a7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceInPlace2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceNew1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceNew1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceNew1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceNew1_Test_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_ReduceNew1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTest_ReduceNew1_Test_vtable {
            destroy: GraphReducerTest_ReduceNew1_Test::dtor,
            delete: |p0| unsafe {
                GraphReducerTest_ReduceNew1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphReducerTest_ReduceNew1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphReducerTest_ReduceNew1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceNew1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let n2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = NewABReducer::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        // Tests A* => B* while creating new nodes.
        for i in 0..3i32 {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            if i == 0 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                600,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                602,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"end".as_ptr(),
                    c"nend".as_ptr(),
                    &raw const end,
                    &raw const nend,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            605,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            let nn2 = Node::InputAt(nend, 0);
            let nn3 = Node::InputAt(nend, 1);
            let nn1 = Node::InputAt(nn2, 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"nn1".as_ptr(),
                    c"nn3->InputAt(0)".as_ptr(),
                    &raw const nn1,
                    &Node::InputAt(nn3, 0),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            611,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"nn1->op()".as_ptr(),
                    &kOpB0.p(),
                    &Node::op(nn1),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            613,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"nn2->op()".as_ptr(),
                    &kOpB1.p(),
                    &Node::op(nn2),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            614,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB1".as_ptr(),
                    c"nn3->op()".as_ptr(),
                    &kOpB1.p(),
                    &Node::op(nn3),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            615,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"nend->op()".as_ptr(),
                    &kOpB2.p(),
                    &Node::op(nend),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            616,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_ReduceNew1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceNew1_Test_test_info_() {
    *GraphReducerTest_ReduceNew1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0712);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceNew1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    587,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                587,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                587,
            ),
            unique_ptr_0712::release({
                *t_4.p() = make_unique_ce61();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceNew1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Wrapping1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Wrapping1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Wrapping1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Wrapping1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Wrapping1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Wrapping1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Wrapping1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Wrapping1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Wrapping1_Test_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_Wrapping1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTest_Wrapping1_Test_vtable {
            destroy: GraphReducerTest_Wrapping1_Test::dtor,
            delete: |p0| unsafe {
                GraphReducerTest_Wrapping1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphReducerTest_Wrapping1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphReducerTest_Wrapping1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Wrapping1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let end =
            TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &1,
                &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut r = A0Wrapper::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &2,
                &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"nend".as_ptr(),
                &raw const end,
                &raw const nend,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TestOperator_ptr_7188(
                &raw mut gtest_ar,
                c"&kOpB1".as_ptr(),
                c"nend->op()".as_ptr(),
                &kOpB1.p(),
                &Node::op(nend),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        633,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"nend->InputCount()".as_ptr(),
                &1,
                &Node::InputCount(nend),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        634,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"nend->InputAt(0)".as_ptr(),
                &raw const end,
                &Node::InputAt(nend, 0),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        635,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static GraphReducerTest_Wrapping1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Wrapping1_Test_test_info_() {
    *GraphReducerTest_Wrapping1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6753);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Wrapping1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                621,
            ),
            unique_ptr_6753::release({
                *t_4.p() = make_unique_7e81();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Wrapping1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Wrapping2_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Wrapping2_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Wrapping2_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Wrapping2_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Wrapping2_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Wrapping2_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Wrapping2_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Wrapping2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Wrapping2_Test_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_Wrapping2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTest_Wrapping2_Test_vtable {
            destroy: GraphReducerTest_Wrapping2_Test::dtor,
            delete: |p0| unsafe {
                GraphReducerTest_Wrapping2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphReducerTest_Wrapping2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphReducerTest_Wrapping2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Wrapping2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let end =
            TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpB0.p() as *const Operator);
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &1,
                &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut r = B0Wrapper::new(GraphReducerTest::graph(this as *mut GraphReducerTest));
        GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"graph()->NodeCount()".as_ptr(),
                &3,
                &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let nend = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"nend".as_ptr(),
                &raw const end,
                &raw const nend,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TestOperator_ptr_7188(
                &raw mut gtest_ar,
                c"&kOpC1".as_ptr(),
                c"nend->op()".as_ptr(),
                &kOpC1.p(),
                &Node::op(nend),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"nend->InputCount()".as_ptr(),
                &1,
                &Node::InputCount(nend),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let n1 = Node::InputAt(nend, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"n1".as_ptr(),
                &raw const end,
                &raw const n1,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TestOperator_ptr_7188(
                &raw mut gtest_ar,
                c"&kOpC1".as_ptr(),
                c"n1->op()".as_ptr(),
                &kOpC1.p(),
                &Node::op(n1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        656,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"n1->InputCount()".as_ptr(),
                &1,
                &Node::InputCount(n1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Node_ptr_Node_ptr(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"n1->InputAt(0)".as_ptr(),
                &raw const end,
                &Node::InputAt(n1, 0),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static GraphReducerTest_Wrapping2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Wrapping2_Test_test_info_() {
    *GraphReducerTest_Wrapping2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b617);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Wrapping2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    639,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                639,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                639,
            ),
            unique_ptr_b617::release({
                *t_4.p() = make_unique_3c26();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Wrapping2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Forwarding1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Forwarding1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Forwarding1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Forwarding1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Forwarding1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Forwarding1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Forwarding1_Test_VTABLE: rt::Const<
    (rt::VTable<GraphReducerTest_Forwarding1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_Forwarding1_Test_vtable {
        destroy: GraphReducerTest_Forwarding1_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_Forwarding1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_Forwarding1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_Forwarding1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Forwarding1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let end = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = A1Forwarder::new();
        // Tests A1(x) => x
        for _ in 0..3i32 {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            673,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpA0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            674,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"graph()->end()".as_ptr(),
                    &raw const n1,
                    &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            675,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_Forwarding1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Forwarding1_Test_test_info_() {
    *GraphReducerTest_Forwarding1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c32);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Forwarding1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    662,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                662,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                662,
            ),
            unique_ptr_1c32::release({
                *t_4.p() = make_unique_93ea();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Forwarding1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding2_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding2_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Forwarding2_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Forwarding2_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Forwarding2_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Forwarding2_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Forwarding2_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Forwarding2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Forwarding2_Test_VTABLE: rt::Const<
    (rt::VTable<GraphReducerTest_Forwarding2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_Forwarding2_Test_vtable {
        destroy: GraphReducerTest_Forwarding2_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_Forwarding2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_Forwarding2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_Forwarding2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Forwarding2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let n2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = A1Forwarder::new();
        // Tests reducing A2(A1(x), A1(y)) => A2(x, y).
        for _ in 0..3i32 {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            693,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpA0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            694,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(end, 0),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            695,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(1)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(end, 1),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            696,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &kOpA2.p(),
                    &Node::op(end),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            697,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"n2->UseCount()".as_ptr(),
                    &0,
                    &Node::UseCount(n2),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            698,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"n3->UseCount()".as_ptr(),
                    &0,
                    &Node::UseCount(n3),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            699,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_Forwarding2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Forwarding2_Test_test_info_() {
    *GraphReducerTest_Forwarding2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9edc);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Forwarding2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    680,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                680,
            ),
            unique_ptr_9edc::release({
                *t_4.p() = make_unique_f78c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Forwarding2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding3_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Forwarding3_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Forwarding3_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Forwarding3_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Forwarding3_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Forwarding3_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Forwarding3_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Forwarding3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Forwarding3_Test_VTABLE: rt::Const<
    (rt::VTable<GraphReducerTest_Forwarding3_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_Forwarding3_Test_vtable {
        destroy: GraphReducerTest_Forwarding3_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_Forwarding3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_Forwarding3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_Forwarding3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Forwarding3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Tests reducing a chain of A1(A1(A1(A1(x)))) => x.
        for i in 0..8i32 {
            let n1 =
                TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
            let mut end = n1;
            for _ in 0..i {
                end = TFGraph::NewNode_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA1.p() as *const Operator,
                    end,
                );
            }
            TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let mut r = A1Forwarder::new();
            for _ in 0..3usize {
                let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
                GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                719,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_TestOperator_ptr_7188(
                        &raw mut gtest_ar,
                        c"&kOpA0".as_ptr(),
                        c"n1->op()".as_ptr(),
                        &kOpA0.p(),
                        &Node::op(n1),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                720,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_Node_ptr_Node_ptr(
                        &raw mut gtest_ar,
                        c"n1".as_ptr(),
                        c"graph()->end()".as_ptr(),
                        &raw const n1,
                        &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                721,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_Forwarding3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Forwarding3_Test_test_info_() {
    *GraphReducerTest_Forwarding3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f004);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Forwarding3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    704,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                704,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                704,
            ),
            unique_ptr_f004::release({
                *t_4.p() = make_unique_6a6b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Forwarding3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceForward1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_ReduceForward1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_ReduceForward1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_ReduceForward1_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_ReduceForward1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_ReduceForward1_Test_vtable {
        destroy: GraphReducerTest_ReduceForward1_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_ReduceForward1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_ReduceForward1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_ReduceForward1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_ReduceForward1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n1 = TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
        let n2 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let n3 = TFGraph::NewNode_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA1.p() as *const Operator,
            n1,
        );
        let end = TFGraph::NewNode_Node_ptr_Node_ptr(
            GraphReducerTest::graph(this as *mut GraphReducerTest),
            kOpA2.p() as *const Operator,
            n2,
            n3,
        );
        TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
        let mut r = InPlaceABReducer::new();
        let mut f = B1Forwarder::new();
        // Tests first reducing A => B, then B1(x) => x.
        for _ in 0..3usize {
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph_Reducer_ptr_Reducer_ptr(
                this as *mut GraphReducerTest,
                &raw mut r as *mut Reducer,
                &raw mut f as *mut Reducer,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            741,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpB0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            742,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Node::IsDead(n2)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_10, string);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                __size_: 55,
                            },
                            743,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"n2->IsDead()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_10.live()
                            }),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(end, 0),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            744,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Node::IsDead(n3)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, string);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                __size_: 55,
                            },
                            745,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"n3->IsDead()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"n1".as_ptr(),
                    c"end->InputAt(0)".as_ptr(),
                    &raw const n1,
                    &Node::InputAt(end, 0),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            746,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpB2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &kOpB2.p(),
                    &Node::op(end),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            747,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"n2->UseCount()".as_ptr(),
                    &0,
                    &Node::UseCount(n2),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            748,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"n3->UseCount()".as_ptr(),
                    &0,
                    &Node::UseCount(n3),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            749,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_ReduceForward1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_ReduceForward1_Test_test_info_() {
    *GraphReducerTest_ReduceForward1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d790);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceForward1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                727,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                727,
            ),
            unique_ptr_d790::release({
                *t_4.p() = make_unique_29bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_ReduceForward1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Sorter1_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Sorter1_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Sorter1_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Sorter1_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Sorter1_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Sorter1_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Sorter1_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Sorter1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Sorter1_Test_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_Sorter1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTest_Sorter1_Test_vtable {
            destroy: GraphReducerTest_Sorter1_Test::dtor,
            delete: |p0| unsafe {
                GraphReducerTest_Sorter1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphReducerTest_Sorter1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphReducerTest_Sorter1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_Sorter1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut r = AB2Sorter::new();
        for i in 0..6i32 {
            let n1 =
                TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
            let n2 = TFGraph::NewNode_Node_ptr(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                kOpA1.p() as *const Operator,
                n1,
            );
            let n3 = TFGraph::NewNode_Node_ptr(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                kOpA1.p() as *const Operator,
                n1,
            );
            let mut end: *mut Node = std::ptr::null_mut::<Node>();
            if i == 0 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n2,
                    n3,
                );
            }
            if i == 1 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n3,
                    n2,
                );
            }
            if i == 2 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n2,
                    n1,
                );
            }
            if i == 3 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n1,
                    n2,
                );
            }
            if i == 4 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n3,
                    n1,
                );
            }
            if i == 5 {
                end = TFGraph::NewNode_Node_ptr_Node_ptr(
                    GraphReducerTest::graph(this as *mut GraphReducerTest),
                    kOpA2.p() as *const Operator,
                    n1,
                    n3,
                );
            }
            TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
            GraphReducerTest::ReduceGraph(this as *mut GraphReducerTest, &raw mut r as *mut Reducer);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"before".as_ptr(),
                    c"graph()->NodeCount()".as_ptr(),
                    &raw const before,
                    &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            773,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA0".as_ptr(),
                    c"n1->op()".as_ptr(),
                    &kOpA0.p(),
                    &Node::op(n1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            774,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA1".as_ptr(),
                    c"n2->op()".as_ptr(),
                    &kOpA1.p(),
                    &Node::op(n2),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            775,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA1".as_ptr(),
                    c"n3->op()".as_ptr(),
                    &kOpA1.p(),
                    &Node::op(n3),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            776,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_TestOperator_ptr_7188(
                    &raw mut gtest_ar,
                    c"&kOpA2".as_ptr(),
                    c"end->op()".as_ptr(),
                    &kOpA2.p(),
                    &Node::op(end),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            777,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_Node_ptr_Node_ptr(
                    &raw mut gtest_ar,
                    c"end".as_ptr(),
                    c"graph()->end()".as_ptr(),
                    &raw const end,
                    &TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            778,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_u32_u32(
                    &raw mut gtest_ar,
                    c"end->InputAt(0)->id()".as_ptr(),
                    c"end->InputAt(1)->id()".as_ptr(),
                    &Node::id(Node::InputAt(end, 0)),
                    &Node::id(Node::InputAt(end, 1)),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            779,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_Sorter1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Sorter1_Test_test_info_() {
    *GraphReducerTest_Sorter1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_673c);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Sorter1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    754,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                754,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                754,
            ),
            unique_ptr_673c::release({
                *t_4.p() = make_unique_3da8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Sorter1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

// Generate a node graph with the given permutations.
pub unsafe fn GenDAG(graph: *mut TFGraph, p3: *mut i32, p2: *mut i32, p1: *mut i32) {
    let level4 = TFGraph::NewNode(graph, kOpA0.p() as *const Operator);
    let mut level3: [*mut Node; 2] = [
        TFGraph::NewNode_Node_ptr(graph, kOpA1.p() as *const Operator, level4),
        TFGraph::NewNode_Node_ptr(graph, kOpA1.p() as *const Operator, level4),
    ];
    let mut level2: [*mut Node; 4] = [
        TFGraph::NewNode_Node_ptr(
            graph,
            kOpA1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(0) as isize),
        ),
        TFGraph::NewNode_Node_ptr(
            graph,
            kOpA1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(1) as isize),
        ),
        TFGraph::NewNode_Node_ptr(
            graph,
            kOpA1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(0) as isize),
        ),
        TFGraph::NewNode_Node_ptr(
            graph,
            kOpA1.p() as *const Operator,
            *(&raw mut level3 as *mut *mut Node).offset(*p3.add(1) as isize),
        ),
    ];
    let mut level1: [*mut Node; 2] = [
        TFGraph::NewNode_Node_ptr_Node_ptr(
            graph,
            kOpA2.p() as *const Operator,
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(0) as isize),
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(1) as isize),
        ),
        TFGraph::NewNode_Node_ptr_Node_ptr(
            graph,
            kOpA2.p() as *const Operator,
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(2) as isize),
            *(&raw mut level2 as *mut *mut Node).offset(*p2.add(3) as isize),
        ),
    ];
    let end = TFGraph::NewNode_Node_ptr_Node_ptr(
        graph,
        kOpA2.p() as *const Operator,
        *(&raw mut level1 as *mut *mut Node).offset(*p1.add(0) as isize),
        *(&raw mut level1 as *mut *mut Node).offset(*p1.add(1) as isize),
    );
    TFGraph::SetEnd(graph, end);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_SortForwardReduce_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_SortForwardReduce_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_SortForwardReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_SortForwardReduce_Test_VTABLE: rt::Const<(
    rt::VTable<GraphReducerTest_SortForwardReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducerTest_SortForwardReduce_Test_vtable {
        destroy: GraphReducerTest_SortForwardReduce_Test::dtor,
        delete: |p0| unsafe {
            GraphReducerTest_SortForwardReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GraphReducerTest_SortForwardReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GraphReducerTest_SortForwardReduce_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const GraphReducerTest_SortForwardReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Tests combined reductions on a series of DAGs.
        for j in 0..2i32 {
            let mut p3: [i32; 2] = [j, 1i32.wrapping_sub(j)];
            for m in 0..2i32 {
                let mut p1: [i32; 2] = [m, 1i32.wrapping_sub(m)];
                for k in 0..24i32 {
                    let mut p2: [i32; 4] = [-1, -1, -1, -1];
                    let mut n = k;
                    let mut d: i32 = 4;
                    while d >= 1 {
                        let mut p: i32 = rt::rem(n, d);
                        for z in 0..4i32 {
                            if *(&raw mut p2 as *mut i32).offset(z as isize) == -1 {
                                if p == 0 {
                                    *(&raw mut p2 as *mut i32).offset(z as isize) = d.wrapping_sub(1);
                                }
                                p = p.wrapping_sub(1);
                            }
                        }
                        n = rt::div(n, d);
                        d = d.wrapping_sub(1);
                    }
                    GenDAG(
                        GraphReducerTest::graph(this as *mut GraphReducerTest),
                        &raw mut p3 as *mut i32,
                        &raw mut p2 as *mut i32,
                        &raw mut p1 as *mut i32,
                    );
                    let mut r1 = AB2Sorter::new();
                    let mut r2 = A1Forwarder::new();
                    let mut r3 = InPlaceABReducer::new();
                    GraphReducerTest::ReduceGraph_Reducer_ptr_Reducer_ptr_Reducer_ptr(
                        this as *mut GraphReducerTest,
                        &raw mut r1 as *mut Reducer,
                        &raw mut r2 as *mut Reducer,
                        &raw mut r3 as *mut Reducer,
                    );
                    let end = TFGraph::end(GraphReducerTest::graph(this as *mut GraphReducerTest));
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_TestOperator_ptr_7188(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"end->op()".as_ptr(),
                            &kOpB2.p(),
                            &Node::op(end),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    836,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    let n1 = Node::InputAt(end, 0);
                    let n2 = Node::InputAt(end, 1);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        CmpHelperNE_Node_ptr_Node_ptr(
                            &raw mut gtest_ar,
                            c"n1".as_ptr(),
                            c"n2".as_ptr(),
                            &raw const n1,
                            &raw const n2,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_4, Message);
                                rt::temp!(t_6, AssertHelper);
                                Message::ctor(t_4.p());
                                let a_5 = t_4.live() as *const Message;
                                AssertHelper::ctor(
                                    t_6.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    839,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_6.live(), a_5);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        CmpHelperLT_u32_u32(
                            &raw mut gtest_ar,
                            c"n1->id()".as_ptr(),
                            c"n2->id()".as_ptr(),
                            &Node::id(n1),
                            &Node::id(n2),
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_7, Message);
                                rt::temp!(t_9, AssertHelper);
                                Message::ctor(t_7.p());
                                let a_8 = t_7.live() as *const Message;
                                AssertHelper::ctor(
                                    t_9.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    840,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_9.live(), a_8);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_TestOperator_ptr_7188(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"n1->op()".as_ptr(),
                            &kOpB2.p(),
                            &Node::op(n1),
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_10, Message);
                                rt::temp!(t_12, AssertHelper);
                                Message::ctor(t_10.p());
                                let a_11 = t_10.live() as *const Message;
                                AssertHelper::ctor(
                                    t_12.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    841,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_12.live(), a_11);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_TestOperator_ptr_7188(
                            &raw mut gtest_ar,
                            c"&kOpB2".as_ptr(),
                            c"n2->op()".as_ptr(),
                            &kOpB2.p(),
                            &Node::op(n2),
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_13, Message);
                                rt::temp!(t_15, AssertHelper);
                                Message::ctor(t_13.p());
                                let a_14 = t_13.live() as *const Message;
                                AssertHelper::ctor(
                                    t_15.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    842,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_15.live(), a_14);
                            }
                        }
                    }
                    let n4 = Node::InputAt(n1, 0);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_TestOperator_ptr_7188(
                            &raw mut gtest_ar,
                            c"&kOpB0".as_ptr(),
                            c"n4->op()".as_ptr(),
                            &kOpB0.p(),
                            &Node::op(n4),
                        );
                        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_16, Message);
                                rt::temp!(t_18, AssertHelper);
                                Message::ctor(t_16.p());
                                let a_17 = t_16.live() as *const Message;
                                AssertHelper::ctor(
                                    t_18.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    844,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_18.live(), a_17);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_Node_ptr_Node_ptr(
                            &raw mut gtest_ar,
                            c"n4".as_ptr(),
                            c"n1->InputAt(1)".as_ptr(),
                            &raw const n4,
                            &Node::InputAt(n1, 1),
                        );
                        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_19, Message);
                                rt::temp!(t_21, AssertHelper);
                                Message::ctor(t_19.p());
                                let a_20 = t_19.live() as *const Message;
                                AssertHelper::ctor(
                                    t_21.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    845,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_21.live(), a_20);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_Node_ptr_Node_ptr(
                            &raw mut gtest_ar,
                            c"n4".as_ptr(),
                            c"n2->InputAt(0)".as_ptr(),
                            &raw const n4,
                            &Node::InputAt(n2, 0),
                        );
                        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_22, Message);
                                rt::temp!(t_24, AssertHelper);
                                Message::ctor(t_22.p());
                                let a_23 = t_22.live() as *const Message;
                                AssertHelper::ctor(
                                    t_24.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    846,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_24.live(), a_23);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_Node_ptr_Node_ptr(
                            &raw mut gtest_ar,
                            c"n4".as_ptr(),
                            c"n2->InputAt(1)".as_ptr(),
                            &raw const n4,
                            &Node::InputAt(n2, 1),
                        );
                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_25, Message);
                                rt::temp!(t_27, AssertHelper);
                                Message::ctor(t_25.p());
                                let a_26 = t_25.live() as *const Message;
                                AssertHelper::ctor(
                                    t_27.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                    847,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_27.live(), a_26);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_SortForwardReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_SortForwardReduce_Test_test_info_() {
    *GraphReducerTest_SortForwardReduce_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5d8);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SortForwardReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    807,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                807,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                807,
            ),
            unique_ptr_d5d8::release({
                *t_4.p() = make_unique_202a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_SortForwardReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Order_Test {
    pub base: GraphReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerTest_Order_Test_vtable {
    pub destroy: unsafe fn(*mut GraphReducerTest_Order_Test),
    pub delete: unsafe fn(*mut GraphReducerTest_Order_Test),
    pub SetUp: unsafe fn(*mut GraphReducerTest_Order_Test),
    pub TearDown: unsafe fn(*mut GraphReducerTest_Order_Test),
    pub TestBody: unsafe fn(*mut GraphReducerTest_Order_Test),
    pub Setup: unsafe fn(*mut GraphReducerTest_Order_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GraphReducerTest_Order_Test_VTABLE: rt::Const<(rt::VTable<GraphReducerTest_Order_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GraphReducerTest_Order_Test_vtable {
            destroy: GraphReducerTest_Order_Test::dtor,
            delete: |p0| unsafe {
                GraphReducerTest_Order_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GraphReducerTest_Order_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GraphReducerTest_Order_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphReducerTest::ctor(this as *mut GraphReducerTest);
        *(this as *mut *const rt::Table) = &raw const GraphReducerTest_Order_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that the order of reducers doesn't matter, as they should be
        // rerun for changed nodes.
        for i in 0..2i32 {
            let n1 =
                TFGraph::NewNode(GraphReducerTest::graph(this as *mut GraphReducerTest), kOpA0.p() as *const Operator);
            let end = TFGraph::NewNode_Node_ptr(
                GraphReducerTest::graph(this as *mut GraphReducerTest),
                kOpA1.p() as *const Operator,
                n1,
            );
            TFGraph::SetEnd(GraphReducerTest::graph(this as *mut GraphReducerTest), end);
            let mut abr = InPlaceABReducer::new();
            let mut bcr = InPlaceBCReducer::new();
            // Tests A* => C* with in-place updates.
            for _ in 0..3usize {
                let before = TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest));
                if i == 0 {
                    GraphReducerTest::ReduceGraph_Reducer_ptr_Reducer_ptr(
                        this as *mut GraphReducerTest,
                        &raw mut abr as *mut Reducer,
                        &raw mut bcr as *mut Reducer,
                    );
                } else {
                    GraphReducerTest::ReduceGraph_Reducer_ptr_Reducer_ptr(
                        this as *mut GraphReducerTest,
                        &raw mut bcr as *mut Reducer,
                        &raw mut abr as *mut Reducer,
                    );
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"before".as_ptr(),
                        c"graph()->NodeCount()".as_ptr(),
                        &raw const before,
                        &TFGraph::NodeCount(GraphReducerTest::graph(this as *mut GraphReducerTest)),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                874,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_TestOperator_ptr_7188(
                        &raw mut gtest_ar,
                        c"&kOpC0".as_ptr(),
                        c"n1->op()".as_ptr(),
                        &kOpC0.p(),
                        &Node::op(n1),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                875,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_TestOperator_ptr_7188(
                        &raw mut gtest_ar,
                        c"&kOpC1".as_ptr(),
                        c"end->op()".as_ptr(),
                        &kOpC1.p(),
                        &Node::op(end),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                876,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_Node_ptr_Node_ptr(
                        &raw mut gtest_ar,
                        c"n1".as_ptr(),
                        c"end->InputAt(0)".as_ptr(),
                        &raw const n1,
                        &Node::InputAt(end, 0),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                                877,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
            }
        }
    }
}

pub static GraphReducerTest_Order_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GraphReducerTest_Order_Test_test_info_() {
    *GraphReducerTest_Order_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5384);
        string::ctor_0(t_1.p(), c"GraphReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Order".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    854,
                );
                t_2.live()
            },
            GetTypeId_GraphReducerTest(),
            SuiteApiResolver_GraphReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                854,
            ),
            SuiteApiResolver_GraphReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/graph-reducer-unittest.cc".as_ptr(),
                854,
            ),
            unique_ptr_5384::release({
                *t_4.p() = make_unique_94d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GraphReducerTest_Order_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphReducerTest::dtor(this as *mut GraphReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAdvancedReducerEditor {
    pub base: AdvancedReducer_Editor,
    pub gmock01_Revisit_16: internal_FunctionMocker_fn_a79f7,
    pub gmock02_Replace_17: internal_FunctionMocker_fn_8182f,
    pub gmock03_Replace_18: internal_FunctionMocker_fn_75714,
    pub gmock04_ReplaceWithValue_19: internal_FunctionMocker_fn_bd149,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAdvancedReducerEditor_vtable {
    pub destroy: unsafe fn(*mut MockAdvancedReducerEditor),
    pub delete: unsafe fn(*mut MockAdvancedReducerEditor),
    pub Replace: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node),
    pub ReplaceWithValue: unsafe fn(*mut MockAdvancedReducerEditor, *mut Node, *mut Node, *mut Node, *mut Node),
}

pub static MockAdvancedReducerEditor_VTABLE: rt::Const<(rt::VTable<MockAdvancedReducerEditor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockAdvancedReducerEditor_vtable {
            destroy: MockAdvancedReducerEditor::dtor,
            delete: |p0| unsafe {
                MockAdvancedReducerEditor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Replace: MockAdvancedReducerEditor::Replace,
            Replace_2: MockAdvancedReducerEditor::Replace_u32,
            Revisit: MockAdvancedReducerEditor::Revisit,
            ReplaceWithValue: MockAdvancedReducerEditor::ReplaceWithValue,
        },
    },));

impl MockAdvancedReducerEditor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut AdvancedReducer_Editor) = AdvancedReducer_Editor::new();
        (*this).base.vptr = &raw const MockAdvancedReducerEditor_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_a79f7::ctor(&raw mut (*this).gmock01_Revisit_16);
        internal_FunctionMocker_fn_8182f::ctor(&raw mut (*this).gmock02_Replace_17);
        internal_FunctionMocker_fn_75714::ctor(&raw mut (*this).gmock03_Replace_18);
        internal_FunctionMocker_fn_bd149::ctor(&raw mut (*this).gmock04_ReplaceWithValue_19);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockAdvancedReducerEditor_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_bd149::dtor(&raw mut (*this).gmock04_ReplaceWithValue_19);
        internal_FunctionMocker_fn_75714::dtor(&raw mut (*this).gmock03_Replace_18);
        internal_FunctionMocker_fn_8182f::dtor(&raw mut (*this).gmock02_Replace_17);
        internal_FunctionMocker_fn_a79f7::dtor(&raw mut (*this).gmock01_Revisit_16);
        AdvancedReducer_Editor::dtor(this as *mut AdvancedReducer_Editor);
    }

    #[inline]
    pub unsafe fn Revisit(this: *mut Self, gmock_a0: *mut Node) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_Revisit_16.base,
            this as *const rt::c_void,
            c"Revisit".as_ptr(),
        );
        internal_FunctionMocker_fn_a79f7::Invoke(&raw mut (*this).gmock01_Revisit_16, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_Revisit(
        ret: *mut internal_MockSpec_fn_3903c,
        this: *mut Self,
        gmock_a0: *const Matcher_Node_ptr,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock01_Revisit_16.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_a79f7::With(
            ret,
            &raw mut (*this).gmock01_Revisit_16,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn Replace(this: *mut Self, gmock_a0: *mut Node, gmock_a1: *mut Node) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock02_Replace_17.base,
            this as *const rt::c_void,
            c"Replace".as_ptr(),
        );
        internal_FunctionMocker_fn_8182f::Invoke(&raw mut (*this).gmock02_Replace_17, gmock_a0, gmock_a1);
    }

    #[inline]
    pub unsafe fn gmock_Replace(
        ret: *mut internal_MockSpec_fn_bd40b,
        this: *mut Self,
        gmock_a0: *const Matcher_Node_ptr,
        gmock_a1: *const Matcher_Node_ptr,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock02_Replace_17.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_8182f::With(
            ret,
            &raw mut (*this).gmock02_Replace_17,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a0)).0,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a1)).0,
        );
    }

    #[inline]
    pub unsafe fn Replace_u32(this: *mut Self, gmock_a0: *mut Node, gmock_a1: *mut Node, gmock_a2: u32) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock03_Replace_18.base,
            this as *const rt::c_void,
            c"Replace".as_ptr(),
        );
        internal_FunctionMocker_fn_75714::Invoke(&raw mut (*this).gmock03_Replace_18, gmock_a0, gmock_a1, gmock_a2);
    }

    #[inline]
    pub unsafe fn ReplaceWithValue(
        this: *mut Self,
        gmock_a0: *mut Node,
        gmock_a1: *mut Node,
        gmock_a2: *mut Node,
        gmock_a3: *mut Node,
    ) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock04_ReplaceWithValue_19.base,
            this as *const rt::c_void,
            c"ReplaceWithValue".as_ptr(),
        );
        internal_FunctionMocker_fn_bd149::Invoke(
            &raw mut (*this).gmock04_ReplaceWithValue_19,
            gmock_a0,
            gmock_a1,
            gmock_a2,
            gmock_a3,
        );
    }

    #[inline]
    pub unsafe fn gmock_ReplaceWithValue(
        ret: *mut internal_MockSpec_fn_a43ec,
        this: *mut Self,
        gmock_a0: *const Matcher_Node_ptr,
        gmock_a1: *const Matcher_Node_ptr,
        gmock_a2: *const Matcher_Node_ptr,
        gmock_a3: *const Matcher_Node_ptr,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock04_ReplaceWithValue_19.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_bd149::With(
            ret,
            &raw mut (*this).gmock04_ReplaceWithValue_19,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a0)).0,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a1)).0,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a2)).0,
            &mut rt::scoped(Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(gmock_a3)).0,
        );
    }
}
