// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/value-numbering-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, Operator_PrintVerbosity};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e7c7_3e7c7, make_unique_084b, make_unique_81a7, make_unique_92c9, make_unique_9cfd,
    make_unique_b124, make_unique_b601, unique_ptr_103c, unique_ptr_3c0b, unique_ptr_5596, unique_ptr_a493,
    unique_ptr_e662,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ValueNumberingReducerTest, SuiteApiResolver_ValueNumberingReducerTest,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
    pub unsafe fn ctor(this: *mut Self, opcode: u16, properties: Flags_Property_u8, value_in: usize, value_out: usize) {
        Operator::ctor(this as *mut Operator, opcode, properties, c"TestOp".as_ptr(), value_in, 0, 0, value_out, 0, 0);
        (*this).base.vptr = &raw const TestOperator_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static kOp0: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_kOp0() {
    TestOperator::ctor(kOp0.start(), 0, Flags_Property_u8::new_Property(Operator::kIdempotent), 0, 1);
}

pub static kOp1: rt::Late<TestOperator> = rt::Late::zeroed();

pub unsafe fn start_kOp1() {
    TestOperator::ctor(kOp1.start(), 1, Flags_Property_u8::new_Property(Operator::kIdempotent), 1, 1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest {
    pub base: TestWithZone,
    pub graph_: TFGraph,
    pub reducer_: ValueNumberingReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest),
    pub Setup: unsafe fn(*mut ValueNumberingReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_VTABLE: rt::Const<(rt::VTable<ValueNumberingReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueNumberingReducerTest_vtable {
            destroy: ValueNumberingReducerTest::dtor,
            delete: |p0| unsafe {
                ValueNumberingReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ValueNumberingReducerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ValueNumberingReducerTest_VTABLE.0.0.slots as *const rt::Table;
        ValueNumberingReducer::dtor(&raw mut (*this).reducer_);
        TestWithZone::dtor(this as *mut TestWithZone);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const ValueNumberingReducerTest_VTABLE.0.0.slots as *const rt::Table;
        TFGraph::ctor(&raw mut (*this).graph_, TestWithZone::zone(this as *mut TestWithZone));
        ValueNumberingReducer::ctor(
            &raw mut (*this).reducer_,
            TestWithZone::zone(this as *mut TestWithZone),
            TFGraph::zone(Self::graph(this)),
        );
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        ValueNumberingReducer::Reduce(&raw mut (*this).reducer_, node)
    }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { &raw mut (*this).graph_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_AllInputsAreChecked_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_AllInputsAreChecked_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test),
    pub Setup:
        unsafe fn(*mut ValueNumberingReducerTest_AllInputsAreChecked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_AllInputsAreChecked_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_AllInputsAreChecked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_AllInputsAreChecked_Test_vtable {
        destroy: ValueNumberingReducerTest_AllInputsAreChecked_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_AllInputsAreChecked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_AllInputsAreChecked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_AllInputsAreChecked_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let na = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp0.p() as *const Operator,
        );
        let nb = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp0.p() as *const Operator,
        );
        let n1 = TFGraph::NewNode_Node_ptr(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp1.p() as *const Operator,
            na,
        );
        let n2 = TFGraph::NewNode_Node_ptr(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp1.p() as *const Operator,
            nb,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n1).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n2).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        53,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n2).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_AllInputsAreChecked_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_AllInputsAreChecked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_AllInputsAreChecked_Test_test_info_() {
    *ValueNumberingReducerTest_AllInputsAreChecked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5596);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllInputsAreChecked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_5596::release({
                *t_4.p() = make_unique_b601();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_AllInputsAreChecked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test),
    pub Setup: unsafe fn(
        *mut ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_vtable {
        destroy: ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp0.p() as *const Operator,
        );
        let n1 = TFGraph::NewNode_Node_ptr(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp1.p() as *const Operator,
            n0,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n1).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Node::Kill(n1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(
                        this as *mut ValueNumberingReducerTest,
                        TFGraph::NewNode_Node_ptr(
                            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                            kOp1.p() as *const Operator,
                            n0,
                        ),
                    )
                    .Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(graph()->NewNode(&kOp1, n0)).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_test_info_() {
    *ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e662);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeadNodesAreNeverReturned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_e662::release({
                *t_4.p() = make_unique_92c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_DeadNodesAreNeverReturned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test),
    pub Setup: unsafe fn(
        *mut ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_vtable {
        destroy: ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut op = rt::room!(TestOperator);
        TestOperator::ctor(&raw mut op, 0, Flags_Property_u8::new_Property(Operator::kNoProperties), 0, 1);
        let n0 = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            &raw mut op as *const Operator,
        );
        let n1 = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            &raw mut op as *const Operator,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n0).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n0).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n1).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        71,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n1).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_test_info_() {
    *ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e7c7_3e7c7);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnlyEliminatableNodesAreReduced".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                66,
            ),
            __Cr_unique_ptr_e7c7_3e7c7::release({
                *t_4.p() = make_unique_9cfd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_OnlyEliminatableNodesAreReduced_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test),
    pub Setup: unsafe fn(
        *mut ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_vtable {
        destroy: ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(inputs, [*mut Node; 16]);
        let mut i: usize = 0;
        while i < size_of::<[i8; 16]>() {
            let mut opcode = ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_TestBody_kMaxInputCount
                .wrapping_add(i) as u16;
            *(inputs as *mut *mut Node).add(i) = TFGraph::NewNode(
                ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                Zone::New_TestOperator_7e57(
                    TestWithZone::zone(this as *mut TestWithZone),
                    &raw mut opcode,
                    &mut Operator::kIdempotent,
                    &mut 0,
                    &mut 1,
                ) as *const Operator,
            );
            i = i.wrapping_add(1);
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= size_of::<[i8; 16]>() {
            let mut input_count_done: bool = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        let mut gtest_trace_83 = rt::room!(ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                &raw mut gtest_trace_83,
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                                83,
                                Message::op_shl_usize(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                        Message::testing_op_shl_i8_array_i8_array_ref_132_cf70c(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_83 = rt::guard(&raw mut gtest_trace_83);
                        while !input_count_done {
                            {
                                let mut op1 = rt::room!(TestOperator);
                                TestOperator::ctor(
                                    &raw mut op1,
                                    input_count as u16,
                                    Flags_Property_u8::new_Property(Operator::kIdempotent),
                                    input_count,
                                    1,
                                );
                                let n1 = TFGraph::NewNode_i32(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    &raw const op1 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let r1 = ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n1);
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r1.Changed()),
                                        expected_result: false,
                                    };
                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_2, Message);
                                            rt::temp!(t_5, string);
                                            rt::temp!(t_4, AssertHelper);
                                            Message::ctor(t_2.p());
                                            let a_3 = t_2.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_4.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size_: 65 }, 88, string::to_string_view({
                                                GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"r1.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_5.live()
                                            }));
                                            AssertHelper::op_assign(t_4.live(), a_3);
                                        }
                                    }
                                }
                                let mut op2 = rt::room!(TestOperator);
                                TestOperator::ctor(
                                    &raw mut op2,
                                    input_count as u16,
                                    Flags_Property_u8::new_Property(Operator::kIdempotent),
                                    input_count,
                                    1,
                                );
                                let n2 = TFGraph::NewNode_i32(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    &raw const op2 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let r2 = ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n2);
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r2.Changed()),
                                        expected_result: true,
                                    };
                                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_6, Message);
                                            rt::temp!(t_9, string);
                                            rt::temp!(t_8, AssertHelper);
                                            Message::ctor(t_6.p());
                                            let a_7 = t_6.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_8.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size_: 65 }, 94, string::to_string_view({
                                                GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"r2.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_9.live()
                                            }));
                                            AssertHelper::op_assign(t_8.live(), a_7);
                                        }
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::Compare_Node_ptr_Node_ptr(
                                        &raw mut gtest_ar,
                                        c"n1".as_ptr(),
                                        c"r2.replacement()".as_ptr(),
                                        &raw const n1,
                                        &r2.replacement(),
                                    );
                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_10, Message);
                                            rt::temp!(t_12, AssertHelper);
                                            Message::ctor(t_10.p());
                                            let a_11 = t_10.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_12.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                95,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_12.live(), a_11);
                                        }
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_test_info_() {
    *ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_103c);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OperatorEqualityNotIdentity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                75,
            ),
            unique_ptr_103c::release({
                *t_4.p() = make_unique_81a7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}

pub const ValueNumberingReducerTest_OperatorEqualityNotIdentity_Test_TestBody_kMaxInputCount: usize = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test),
    pub Setup: unsafe fn(
        *mut ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_vtable {
        destroy: ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(inputs, [*mut Node; 16]);
        let mut i: usize = 0;
        while i < size_of::<[i8; 16]>() {
            let mut opcode = 2usize.wrapping_add(i) as u16;
            *(inputs as *mut *mut Node).add(i) = TFGraph::NewNode(
                ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                Zone::New_TestOperator_7e57(
                    TestWithZone::zone(this as *mut TestWithZone),
                    &raw mut opcode,
                    &mut Operator::kIdempotent,
                    &mut 0,
                    &mut 1,
                ) as *const Operator,
            );
            i = i.wrapping_add(1);
        }
        let mut input_count_i: usize = 0;
        while input_count_i <= size_of::<[i8; 16]>() {
            let mut input_count_done: bool = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    {
                        let mut gtest_trace_108 = rt::room!(ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                &raw mut gtest_trace_108,
                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                                108,
                                Message::op_shl_usize(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                        Message::testing_op_shl_i8_array_i8_array_ref_132_cf70c(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"input_count".as_ptr() as *const [i8; 12],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    input_count,
                                ),
                            );
                        }
                        let _gtest_trace_108 = rt::guard(&raw mut gtest_trace_108);
                        while !input_count_done {
                            {
                                let mut op1 = rt::room!(TestOperator);
                                TestOperator::ctor(
                                    &raw mut op1,
                                    1,
                                    Flags_Property_u8::new_Property(Operator::kIdempotent),
                                    input_count,
                                    1,
                                );
                                let n = TFGraph::NewNode_i32(
                                    ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                    &raw const op1 as *const Operator,
                                    input_count as i32,
                                    inputs as *const *mut Node,
                                    false,
                                );
                                let mut r =
                                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n);
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                        expected_result: false,
                                    };
                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_2, Message);
                                            rt::temp!(t_5, string);
                                            rt::temp!(t_4, AssertHelper);
                                            Message::ctor(t_2.p());
                                            let a_3 = t_2.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_4.p(), TestPartResult::kNonFatalFailure, string_view { __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size_: 65 }, 112, string::to_string_view({
                                                GetBoolAssertionFailureMessage(t_5.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                                t_5.live()
                                            }));
                                            AssertHelper::op_assign(t_4.live(), a_3);
                                        }
                                    }
                                }
                                r = ValueNumberingReducerTest::Reduce(
                                    this as *mut ValueNumberingReducerTest,
                                    TFGraph::NewNode_i32(
                                        ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                        &raw const op1 as *const Operator,
                                        input_count as i32,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                );
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                        expected_result: true,
                                    };
                                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_6, Message);
                                            rt::temp!(t_9, string);
                                            rt::temp!(t_8, AssertHelper);
                                            Message::ctor(t_6.p());
                                            let a_7 = t_6.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_8.p(), TestPartResult::kFatalFailure, string_view { __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size_: 65 }, 115, string::to_string_view({
                                                GetBoolAssertionFailureMessage(t_9.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_9.live()
                                            }));
                                            AssertHelper::op_assign(t_8.live(), a_7);
                                        }
                                        return;
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::Compare_Node_ptr_Node_ptr(
                                        &raw mut gtest_ar,
                                        c"n".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const n,
                                        &r.replacement(),
                                    );
                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_10, Message);
                                            rt::temp!(t_12, AssertHelper);
                                            Message::ctor(t_10.p());
                                            let a_11 = t_10.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_12.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                116,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_12.live(), a_11);
                                        }
                                    }
                                }
                                r = ValueNumberingReducerTest::Reduce(
                                    this as *mut ValueNumberingReducerTest,
                                    TFGraph::NewNode_i32(
                                        ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
                                        &raw const op1 as *const Operator,
                                        input_count as i32,
                                        inputs as *const *mut Node,
                                        false,
                                    ),
                                );
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(r.Changed()),
                                        expected_result: true,
                                    };
                                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_13, Message);
                                            rt::temp!(t_16, string);
                                            rt::temp!(t_15, AssertHelper);
                                            Message::ctor(t_13.p());
                                            let a_14 = t_13.live() as *const Message;
                                            AssertHelper::ctor_string_view(t_15.p(), TestPartResult::kFatalFailure, string_view { __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(), __size_: 65 }, 119, string::to_string_view({
                                                GetBoolAssertionFailureMessage(t_16.p(), &raw const gtest_are_.assertion_result, c"r.Changed()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                                t_16.live()
                                            }));
                                            AssertHelper::op_assign(t_15.live(), a_14);
                                        }
                                        return;
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::Compare_Node_ptr_Node_ptr(
                                        &raw mut gtest_ar,
                                        c"n".as_ptr(),
                                        c"r.replacement()".as_ptr(),
                                        &raw const n,
                                        &r.replacement(),
                                    );
                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_17, Message);
                                            rt::temp!(t_19, AssertHelper);
                                            Message::ctor(t_17.p());
                                            let a_18 = t_17.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_19.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc"
                                                    .as_ptr(),
                                                120,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_19.live(), a_18);
                                        }
                                    }
                                }
                            }
                            input_count_done = true;
                        }
                    }
                }
            }
            input_count_i = input_count_i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_test_info_() {
    *ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a493);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubsequentReductionsYieldTheSameNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_a493::release({
                *t_4.p() = make_unique_084b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_SubsequentReductionsYieldTheSameNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_WontReplaceNodeWithItself_Test {
    pub base: ValueNumberingReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_vtable {
    pub destroy: unsafe fn(*mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test),
    pub delete: unsafe fn(*mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test),
    pub SetUp: unsafe fn(*mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test),
    pub TearDown: unsafe fn(*mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test),
    pub TestBody: unsafe fn(*mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test),
    pub Setup: unsafe fn(
        *mut ValueNumberingReducerTest_WontReplaceNodeWithItself_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_VTABLE: rt::Const<(
    rt::VTable<ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_vtable {
        destroy: ValueNumberingReducerTest_WontReplaceNodeWithItself_Test::dtor,
        delete: |p0| unsafe {
            ValueNumberingReducerTest_WontReplaceNodeWithItself_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ValueNumberingReducerTest_WontReplaceNodeWithItself_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ValueNumberingReducerTest_WontReplaceNodeWithItself_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let n = TFGraph::NewNode(
            ValueNumberingReducerTest::graph(this as *mut ValueNumberingReducerTest),
            kOp0.p() as *const Operator,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        127,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    ValueNumberingReducerTest::Reduce(this as *mut ValueNumberingReducerTest, n).Changed(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            __size_: 65,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Reduce(n).Changed()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ValueNumberingReducerTest::ctor(this as *mut ValueNumberingReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_test_info_() {
    *ValueNumberingReducerTest_WontReplaceNodeWithItself_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c0b);
        string::ctor_0(t_1.p(), c"ValueNumberingReducerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WontReplaceNodeWithItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            GetTypeId_ValueNumberingReducerTest(),
            SuiteApiResolver_ValueNumberingReducerTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver_ValueNumberingReducerTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/value-numbering-reducer-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_3c0b::release({
                *t_4.p() = make_unique_b124();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueNumberingReducerTest_WontReplaceNodeWithItself_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ValueNumberingReducerTest::dtor(this as *mut ValueNumberingReducerTest); }
}
