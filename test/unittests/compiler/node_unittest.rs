// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_09e2_709e2, __Cr_unique_ptr_10ed_610ed, __Cr_unique_ptr_5f30_05f30, __Cr_unique_ptr_6ddd_66ddd,
    __Cr_unique_ptr_7a88_e7a88, __Cr_unique_ptr_e533_4e533, make_unique_T_712, unique_ptr_0094, unique_ptr_113f,
    unique_ptr_2e79, unique_ptr_34ee, unique_ptr_380a, unique_ptr_4c4b, unique_ptr_5600, unique_ptr_5d50,
    unique_ptr_5f94, unique_ptr_6fcc, unique_ptr_7184, unique_ptr_7517, unique_ptr_7f44, unique_ptr_84b9,
    unique_ptr_9387, unique_ptr_949a, unique_ptr_9577, unique_ptr_a4ec, unique_ptr_aca9, unique_ptr_b2c2,
    unique_ptr_bc9a, unique_ptr_d6e7, unique_ptr_df25, unique_ptr_e0a1, unique_ptr_e1a3,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::set::multiset;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_Node_ptr_458a, tuple_Node_ptr_96ef, tuple_Node_ptr_9e96, tuple_Node_ptr_Node_ptr,
    tuple_Node_ptr_Node_ptr_Node_ptr,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9,
};
use crate::src::compiler::node::{
    Node, Node_Inputs_const_iterator, Node_UseEdges_iterator, Node_Uses, Node_Uses_const_iterator,
};
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::copies::lib::set::op_eq_Node_ptr_b462;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher_Node_ptr, Contains_Node_ptr, ElementsAre_Node_ptr_147d, ElementsAre_Node_ptr_710a,
    ElementsAre_Node_ptr_Node_ptr, ElementsAre_Node_ptr_Node_ptr_Node_ptr, ElementsAre_Node_ptr_f85e,
    UnorderedElementsAre_Node_ptr, UnorderedElementsAre_Node_ptr_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_NodeTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAreArrayMatcher, ElementsAreArray_usize, ElementsAreMatcher, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcher_3f99, PredicateFormatterFromMatcher_ee2c, UnorderedElementsAreMatcher,
    internal_MakePredicateFormatterFromMatcher_T_1737_827cb, internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_vtable {
    pub destroy: unsafe fn(*mut NodeTest),
    pub delete: unsafe fn(*mut NodeTest),
    pub SetUp: unsafe fn(*mut NodeTest),
    pub TearDown: unsafe fn(*mut NodeTest),
    pub TestBody: unsafe fn(*mut NodeTest),
    pub Setup: unsafe fn(*mut NodeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_VTABLE: rt::Const<(rt::VTable<NodeTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_vtable {
        destroy: NodeTest::dtor,
        delete: |p0| unsafe {
            NodeTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const NodeTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub const kOpcode0: IrOpcode_Value = 0;

pub static kOpcode0_: rt::Const<IrOpcode_Value> = rt::Const::new(kOpcode0);

pub const kOpcode1: IrOpcode_Value = 1;

pub const kOpcode2: IrOpcode_Value = 2;

pub const kOpcode3: IrOpcode_Value = 3;

pub static kOp0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp0() {
    Operator::ctor(
        kOp0.start(),
        kOpcode0 as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Op0".as_ptr(),
        0,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kOp1: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp1() {
    Operator::ctor(
        kOp1.start(),
        kOpcode1 as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Op1".as_ptr(),
        1,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kOp2: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp2() {
    Operator::ctor(
        kOp2.start(),
        kOpcode2 as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Op2".as_ptr(),
        2,
        0,
        0,
        1,
        0,
        0,
    );
}

pub static kOp3: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kOp3() {
    Operator::ctor(
        kOp3.start(),
        kOpcode3 as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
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
pub struct NodeTest_New_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_New_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_New_Test),
    pub delete: unsafe fn(*mut NodeTest_New_Test),
    pub SetUp: unsafe fn(*mut NodeTest_New_Test),
    pub TearDown: unsafe fn(*mut NodeTest_New_Test),
    pub TestBody: unsafe fn(*mut NodeTest_New_Test),
    pub Setup: unsafe fn(*mut NodeTest_New_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_New_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_New_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_New_Test_vtable {
            destroy: NodeTest_New_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_New_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_New_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_New_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_New_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"1U".as_ptr(), c"node->id()".as_ptr(), &1, &Node::id(node));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        42,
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(&Node::uses(node))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        44,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->InputCount()".as_ptr(),
                &0,
                &Node::InputCount(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f::<Operator>(
                &raw mut gtest_ar,
                c"&kOp0".as_ptr(),
                c"node->op()".as_ptr(),
                &kOp0.p(),
                &Node::op(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Value_Value(
                &raw mut gtest_ar,
                c"kOpcode0".as_ptr(),
                c"node->opcode()".as_ptr(),
                kOpcode0_.p(),
                &Node::opcode(node),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static NodeTest_New_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_New_Test_test_info_() {
    *NodeTest_New_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fcc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"New".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_6fcc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_New_Test>>(
                    TestFactoryImpl::<NodeTest_New_Test>::internal_new_db1fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_New_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NewWithInputs_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NewWithInputs_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NewWithInputs_Test),
    pub delete: unsafe fn(*mut NodeTest_NewWithInputs_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NewWithInputs_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NewWithInputs_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NewWithInputs_Test),
    pub Setup: unsafe fn(*mut NodeTest_NewWithInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NewWithInputs_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_NewWithInputs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_NewWithInputs_Test_vtable {
            destroy: NodeTest_NewWithInputs_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_NewWithInputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_NewWithInputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_NewWithInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_NewWithInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        54,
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
                c"n0->InputCount()".as_ptr(),
                &0,
                &Node::InputCount(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ee2c::internal_call_Uses_i8_ptr_Uses_ref_const_1693_e0228(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    UnorderedElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(UnorderedElementsAre_Node_ptr(n1)),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        58,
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
                c"0".as_ptr(),
                c"n1->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        59,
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
                c"1".as_ptr(),
                c"n1->InputCount()".as_ptr(),
                &1,
                &Node::InputCount(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"n0".as_ptr(),
                c"n1->InputAt(0)".as_ptr(),
                &raw const n0,
                &Node::InputAt(n1, 0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"n0->UseCount()".as_ptr(),
                &2,
                &Node::UseCount(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Uses_i8_ptr_Uses_ref_const_1693_90685(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(UnorderedElementsAre_Node_ptr_Node_ptr(n1, n2)), c"n0->uses()".as_ptr(), &Node::uses(n0));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ee2c::internal_call_Uses_i8_ptr_Uses_ref_const_1693_e0228(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    UnorderedElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(UnorderedElementsAre_Node_ptr(n2)),
                c"n1->uses()".as_ptr(),
                &Node::uses(n1),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"n2->InputCount()".as_ptr(),
                &2,
                &Node::InputCount(n2),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"n0".as_ptr(),
                c"n2->InputAt(0)".as_ptr(),
                &raw const n0,
                &Node::InputAt(n2, 0),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"n1".as_ptr(),
                c"n2->InputAt(1)".as_ptr(),
                &raw const n1,
                &Node::InputAt(n2, 1),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static NodeTest_NewWithInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NewWithInputs_Test_test_info_() {
    *NodeTest_NewWithInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e79);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewWithInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_2e79::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NewWithInputs_Test>>(TestFactoryImpl::<
                    NodeTest_NewWithInputs_Test,
                >::internal_new_bd07e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_NewWithInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorEmpty_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test),
    pub delete: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test),
    pub SetUp: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test),
    pub TearDown: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test),
    pub TestBody: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test),
    pub Setup: unsafe fn(*mut NodeTest_InputIteratorEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_InputIteratorEmpty_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_InputIteratorEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_InputIteratorEmpty_Test_vtable {
            destroy: NodeTest_InputIteratorEmpty_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_InputIteratorEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_InputIteratorEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_InputIteratorEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_InputIteratorEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_d932c(&raw mut gtest_ar, c"node->inputs().begin()".as_ptr(), c"node->inputs().end()".as_ptr(), &Node::inputs(node).begin(), &Node::inputs(node).end());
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_InputIteratorEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_InputIteratorEmpty_Test_test_info_() {
    *NodeTest_InputIteratorEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InputIteratorEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_bc9a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_InputIteratorEmpty_Test>>(TestFactoryImpl::<
                    NodeTest_InputIteratorEmpty_Test,
                >::internal_new_549fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_InputIteratorEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorOne_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorOne_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_InputIteratorOne_Test),
    pub delete: unsafe fn(*mut NodeTest_InputIteratorOne_Test),
    pub SetUp: unsafe fn(*mut NodeTest_InputIteratorOne_Test),
    pub TearDown: unsafe fn(*mut NodeTest_InputIteratorOne_Test),
    pub TestBody: unsafe fn(*mut NodeTest_InputIteratorOne_Test),
    pub Setup: unsafe fn(*mut NodeTest_InputIteratorOne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_InputIteratorOne_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_InputIteratorOne_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_InputIteratorOne_Test_vtable {
            destroy: NodeTest_InputIteratorOne_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_InputIteratorOne_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_InputIteratorOne_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_InputIteratorOne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_InputIteratorOne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_6603d(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n0)),
                c"n1->inputs()".as_ptr(),
                &Node::inputs(n1),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_InputIteratorOne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_InputIteratorOne_Test_test_info_() {
    *NodeTest_InputIteratorOne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6ddd_66ddd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InputIteratorOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                79,
            ),
            __Cr_unique_ptr_6ddd_66ddd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_InputIteratorOne_Test>>(TestFactoryImpl::<
                    NodeTest_InputIteratorOne_Test,
                >::internal_new_b2845(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_InputIteratorOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorTwo_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InputIteratorTwo_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_InputIteratorTwo_Test),
    pub delete: unsafe fn(*mut NodeTest_InputIteratorTwo_Test),
    pub SetUp: unsafe fn(*mut NodeTest_InputIteratorTwo_Test),
    pub TearDown: unsafe fn(*mut NodeTest_InputIteratorTwo_Test),
    pub TestBody: unsafe fn(*mut NodeTest_InputIteratorTwo_Test),
    pub Setup: unsafe fn(*mut NodeTest_InputIteratorTwo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_InputIteratorTwo_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_InputIteratorTwo_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_InputIteratorTwo_Test_vtable {
            destroy: NodeTest_InputIteratorTwo_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_InputIteratorTwo_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_InputIteratorTwo_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_InputIteratorTwo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_InputIteratorTwo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_596bf(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr(n0, n1)), c"n2->inputs()".as_ptr(), &Node::inputs(n2));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_InputIteratorTwo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_InputIteratorTwo_Test_test_info_() {
    *NodeTest_InputIteratorTwo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9387);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InputIteratorTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_9387::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_InputIteratorTwo_Test>>(TestFactoryImpl::<
                    NodeTest_InputIteratorTwo_Test,
                >::internal_new_dd78c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_InputIteratorTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorEmpty_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test),
    pub delete: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test),
    pub SetUp: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test),
    pub TearDown: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test),
    pub TestBody: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test),
    pub Setup: unsafe fn(*mut NodeTest_UseIteratorEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_UseIteratorEmpty_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_UseIteratorEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_UseIteratorEmpty_Test_vtable {
            destroy: NodeTest_UseIteratorEmpty_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_UseIteratorEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_UseIteratorEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_UseIteratorEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_UseIteratorEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_abbf3(&raw mut gtest_ar, c"node->uses().begin()".as_ptr(), c"node->uses().end()".as_ptr(), &Node::uses(node).begin(), &Node::uses(node).end());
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_UseIteratorEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_UseIteratorEmpty_Test_test_info_() {
    *NodeTest_UseIteratorEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseIteratorEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_d6e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_UseIteratorEmpty_Test>>(TestFactoryImpl::<
                    NodeTest_UseIteratorEmpty_Test,
                >::internal_new_416b5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_UseIteratorEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorOne_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorOne_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_UseIteratorOne_Test),
    pub delete: unsafe fn(*mut NodeTest_UseIteratorOne_Test),
    pub SetUp: unsafe fn(*mut NodeTest_UseIteratorOne_Test),
    pub TearDown: unsafe fn(*mut NodeTest_UseIteratorOne_Test),
    pub TestBody: unsafe fn(*mut NodeTest_UseIteratorOne_Test),
    pub Setup: unsafe fn(*mut NodeTest_UseIteratorOne_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_UseIteratorOne_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_UseIteratorOne_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_UseIteratorOne_Test_vtable {
            destroy: NodeTest_UseIteratorOne_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_UseIteratorOne_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_UseIteratorOne_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_UseIteratorOne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_UseIteratorOne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n1)),
                c"n0->uses()".as_ptr(),
                &Node::uses(n0),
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_UseIteratorOne_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_UseIteratorOne_Test_test_info_() {
    *NodeTest_UseIteratorOne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0094);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseIteratorOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_0094::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_UseIteratorOne_Test>>(TestFactoryImpl::<
                    NodeTest_UseIteratorOne_Test,
                >::internal_new_4ca86(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_UseIteratorOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorTwo_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_UseIteratorTwo_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_UseIteratorTwo_Test),
    pub delete: unsafe fn(*mut NodeTest_UseIteratorTwo_Test),
    pub SetUp: unsafe fn(*mut NodeTest_UseIteratorTwo_Test),
    pub TearDown: unsafe fn(*mut NodeTest_UseIteratorTwo_Test),
    pub TestBody: unsafe fn(*mut NodeTest_UseIteratorTwo_Test),
    pub Setup: unsafe fn(*mut NodeTest_UseIteratorTwo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_UseIteratorTwo_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_UseIteratorTwo_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_UseIteratorTwo_Test_vtable {
            destroy: NodeTest_UseIteratorTwo_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_UseIteratorTwo_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_UseIteratorTwo_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_UseIteratorTwo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_UseIteratorTwo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Uses_i8_ptr_Uses_ref_const_1693_90685(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(UnorderedElementsAre_Node_ptr_Node_ptr(n1, n2)), c"n0->uses()".as_ptr(), &Node::uses(n0));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static NodeTest_UseIteratorTwo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_UseIteratorTwo_Test_test_info_() {
    *NodeTest_UseIteratorTwo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df25);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UseIteratorTwo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_df25::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_UseIteratorTwo_Test>>(TestFactoryImpl::<
                    NodeTest_UseIteratorTwo_Test,
                >::internal_new_da5ee(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_UseIteratorTwo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_OwnedBy_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_OwnedBy_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_OwnedBy_Test),
    pub delete: unsafe fn(*mut NodeTest_OwnedBy_Test),
    pub SetUp: unsafe fn(*mut NodeTest_OwnedBy_Test),
    pub TearDown: unsafe fn(*mut NodeTest_OwnedBy_Test),
    pub TestBody: unsafe fn(*mut NodeTest_OwnedBy_Test),
    pub Setup: unsafe fn(*mut NodeTest_OwnedBy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_OwnedBy_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_OwnedBy_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_OwnedBy_Test_vtable {
            destroy: NodeTest_OwnedBy_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_OwnedBy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_OwnedBy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_OwnedBy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_OwnedBy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n0)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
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
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n0)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n1, n1)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n1)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n0)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n1, n1)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n2, n2)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n2->OwnedBy(n2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n1)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n2)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n1, n2)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy_Node_ptr(n0, n1, n2)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1, n2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        Node::ReplaceInput(n2, 0, n2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n1)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n1, n2)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        Node::ReplaceInput(n2, 1, n0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n0, n1)),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n0->OwnedBy(n1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::OwnedBy(n1, n2)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n1->OwnedBy(n2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
    }
}

pub static NodeTest_OwnedBy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_OwnedBy_Test_test_info_() {
    *NodeTest_OwnedBy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5f30_05f30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OwnedBy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                117,
            ),
            __Cr_unique_ptr_5f30_05f30::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_OwnedBy_Test>>(TestFactoryImpl::<
                    NodeTest_OwnedBy_Test,
                >::internal_new_70b1a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_OwnedBy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceUsesNone_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceUsesNone_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test),
    pub delete: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test),
    pub SetUp: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test),
    pub TearDown: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test),
    pub TestBody: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test),
    pub Setup: unsafe fn(*mut NodeTest_ReplaceUsesNone_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_ReplaceUsesNone_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_ReplaceUsesNone_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_ReplaceUsesNone_Test_vtable {
            destroy: NodeTest_ReplaceUsesNone_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_ReplaceUsesNone_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_ReplaceUsesNone_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_ReplaceUsesNone_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_ReplaceUsesNone_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        let mut n0_n1: [*mut Node; 2] = [n0, n1];
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp2.p(),
            2,
            &raw mut n0_n1 as *const *mut Node,
            false,
        );
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            42,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(&Node::uses(node))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Node::ReplaceUses(node, n0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(&Node::uses(node))),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Node::ReplaceUses(node, n1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(&Node::uses(node))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Node::ReplaceUses(node, n2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node_Uses::empty(&Node::uses(node))),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->uses().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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

pub static NodeTest_ReplaceUsesNone_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_ReplaceUsesNone_Test_test_info_() {
    *NodeTest_ReplaceUsesNone_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceUsesNone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_e0a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_ReplaceUsesNone_Test>>(TestFactoryImpl::<
                    NodeTest_ReplaceUsesNone_Test,
                >::internal_new_e06c6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_ReplaceUsesNone_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendInput_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendInput_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_AppendInput_Test),
    pub delete: unsafe fn(*mut NodeTest_AppendInput_Test),
    pub SetUp: unsafe fn(*mut NodeTest_AppendInput_Test),
    pub TearDown: unsafe fn(*mut NodeTest_AppendInput_Test),
    pub TestBody: unsafe fn(*mut NodeTest_AppendInput_Test),
    pub Setup: unsafe fn(*mut NodeTest_AppendInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_AppendInput_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_AppendInput_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_AppendInput_Test_vtable {
            destroy: NodeTest_AppendInput_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_AppendInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_AppendInput_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_AppendInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_AppendInput_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            12345,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            true,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_6603d(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n0)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_596bf(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr(n0, n1)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_a61b1(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr_Node_ptr(n0, n1, n0)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_458a>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_8d4fd(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_458a>>(ElementsAre_Node_ptr_f85e(n0, n1, n0, n0)), c"node->inputs()".as_ptr(), &Node::inputs(node));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_96ef>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_42d62(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_96ef>>(ElementsAre_Node_ptr_710a(n0, n1, n0, n0, n1)), c"node->inputs()".as_ptr(), &Node::inputs(node));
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
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static NodeTest_AppendInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_AppendInput_Test_test_info_() {
    *NodeTest_AppendInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_10ed_610ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                158,
            ),
            __Cr_unique_ptr_10ed_610ed::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_AppendInput_Test>>(TestFactoryImpl::<
                    NodeTest_AppendInput_Test,
                >::internal_new_47bb6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_AppendInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimThenAppend_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimThenAppend_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_TrimThenAppend_Test),
    pub delete: unsafe fn(*mut NodeTest_TrimThenAppend_Test),
    pub SetUp: unsafe fn(*mut NodeTest_TrimThenAppend_Test),
    pub TearDown: unsafe fn(*mut NodeTest_TrimThenAppend_Test),
    pub TestBody: unsafe fn(*mut NodeTest_TrimThenAppend_Test),
    pub Setup: unsafe fn(*mut NodeTest_TrimThenAppend_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_TrimThenAppend_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_TrimThenAppend_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_TrimThenAppend_Test_vtable {
            destroy: NodeTest_TrimThenAppend_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_TrimThenAppend_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_TrimThenAppend_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_TrimThenAppend_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_TrimThenAppend_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            2,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            3,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n4 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            4,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n5 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            5,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n6 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            6,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n7 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            7,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n8 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            8,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n9 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            9,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            12345,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            true,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n0,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_6603d(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n0)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Node::TrimInputCount(node, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n1,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_6603d(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n1)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n2,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_596bf(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr(n1, n2)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        Node::TrimInputCount(node, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_6603d(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(n1)),
                c"node->inputs()".as_ptr(),
                &Node::inputs(node),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n3,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_596bf(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr(n1, n3)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n4,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_a61b1(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr_Node_ptr(n1, n3, n4)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n5,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, basic_string<i8>);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_458a>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_8d4fd(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_458a>>(ElementsAre_Node_ptr_f85e(n1, n3, n4, n5)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n6,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_96ef>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_42d62(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_96ef>>(ElementsAre_Node_ptr_710a(n1, n3, n4, n5, n6)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n7,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_9e96>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_0777e(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_9e96>>(ElementsAre_Node_ptr_147d(n1, n3, n4, n5, n6, n7)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        Node::TrimInputCount(node, 4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_458a>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_8d4fd(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_458a>>(ElementsAre_Node_ptr_f85e(n1, n3, n4, n5)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor(
                        t_74.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n8,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_78, basic_string<i8>);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_78.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_78.live()
                        }),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_96ef>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_42d62(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_96ef>>(ElementsAre_Node_ptr_710a(n1, n3, n4, n5, n8)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        Node::AppendInput(
            node,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            n9,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Node::inputs(node).empty()),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_85, basic_string<i8>);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        239,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_85.p(),
                                &raw const gtest_are_.assertion_result,
                                c"node->inputs().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_85.live()
                        }),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_9e96>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_0777e(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_9e96>>(ElementsAre_Node_ptr_147d(n1, n3, n4, n5, n8, n9)), c"node->inputs()".as_ptr(), &Node::inputs(node));
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
    }
}

pub static NodeTest_TrimThenAppend_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_TrimThenAppend_Test_test_info_() {
    *NodeTest_TrimThenAppend_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrimThenAppend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_a4ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_TrimThenAppend_Test>>(TestFactoryImpl::<
                    NodeTest_TrimThenAppend_Test,
                >::internal_new_4b07b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_TrimThenAppend_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_BigNodes_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_BigNodes_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_BigNodes_Test),
    pub delete: unsafe fn(*mut NodeTest_BigNodes_Test),
    pub SetUp: unsafe fn(*mut NodeTest_BigNodes_Test),
    pub TearDown: unsafe fn(*mut NodeTest_BigNodes_Test),
    pub TestBody: unsafe fn(*mut NodeTest_BigNodes_Test),
    pub Setup: unsafe fn(*mut NodeTest_BigNodes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_BigNodes_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_BigNodes_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_BigNodes_Test_vtable {
            destroy: NodeTest_BigNodes_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_BigNodes_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_BigNodes_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_BigNodes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_BigNodes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(inputs, [*mut Node; NodeTest_BigNodes_Test_TestBody_kMaxSize as usize]);
        let n0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kOp0.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let n1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kOp1.p(),
            1,
            &raw const n0,
            false,
        );
        for i in 0..NodeTest_BigNodes_Test_TestBody_kMaxSize {
            *(inputs as *mut *mut Node).offset(i as isize) = if (i & 1) != 0 { n0 } else { n1 };
        }
        let mut size: i32 = 13;
        while size <= NodeTest_BigNodes_Test_TestBody_kMaxSize {
            let node = Node::New(
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
                12345,
                kOp0.p(),
                size,
                inputs as *const *mut Node,
                false,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"size".as_ptr(),
                    c"node->InputCount()".as_ptr(),
                    &raw const size,
                    &Node::InputCount(node),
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            257,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            for i in 0..size {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                        &raw mut gtest_ar,
                        c"inputs[i]".as_ptr(),
                        c"node->InputAt(i)".as_ptr(),
                        (inputs as *mut *mut Node).offset(i as isize),
                        &Node::InputAt(node, i),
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
                                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                                260,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::internal_call_Uses_i8_ptr_Uses_ref_const_1693_687ab(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(Contains_Node_ptr(node)), c"n0->uses()".as_ptr(), &Node::uses(n0));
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            263,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::internal_call_Uses_i8_ptr_Uses_ref_const_1693_687ab(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(Contains_Node_ptr(node)), c"n1->uses()".as_ptr(), &Node::uses(n1));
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
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            264,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_14, ElementsAreArrayMatcher<*mut Node>);
                    rt::temp!(t_13, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<*mut Node>>);
                    internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d::<*mut Node>(t_13.p(), {
                        ElementsAreArray_usize::<*mut Node>(t_14.p(), inputs as *const *mut Node, size as usize);
                        t_14.live()
                    });
                    PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<*mut Node>>::internal_call_Inputs_i8_ptr_Inputs_ref_const_1693_646a5(&raw mut gtest_ar, t_13.live(), c"node->inputs()".as_ptr(), &Node::inputs(node));
                }
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            size = size.wrapping_add(9);
        }
    }
}

pub static NodeTest_BigNodes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_BigNodes_Test_test_info_() {
    *NodeTest_BigNodes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9577);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BigNodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_9577::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_BigNodes_Test>>(TestFactoryImpl::<
                    NodeTest_BigNodes_Test,
                >::internal_new_d7b26(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_BigNodes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

pub const NodeTest_BigNodes_Test_TestBody_kMaxSize: i32 = 512;

pub unsafe fn CheckUseChain(node: *mut Node, uses: *mut *mut Node, use_count: i32) {
    // Check ownership.
    if use_count == 1 {
        rt::check!(Node::OwnedBy(node, *uses.add(0)), V8_Fatal, c"node->OwnedBy(uses[0])");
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
                rt::check!(!Node::OwnedBy(node, *uses.offset(i as isize)), V8_Fatal, c"!node->OwnedBy(uses[i])");
            }
        } else {
            // If all uses are the same, check that node is owned by that use.
            rt::check!(Node::OwnedBy(node, first_use), V8_Fatal, c"node->OwnedBy(first_use)");
        }
    }
    // Check the self-reported use count.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(use_count, Node::UseCount(node));
    rt::check!(_cmp, V8_Fatal, c"use_count == node->UseCount()");
    // Build the expectation set.
    rt::local!(expect_set, multiset<*mut Node>);
    <multiset<*mut Node>>::ctor(expect_set);
    let _expect_set = rt::guard(expect_set);
    for i in 0..use_count {
        <multiset<*mut Node>>::__Cr_insert_Node_ptr_ref_61a45(expect_set, *uses.offset(i as isize));
    }
    {
        // Check that iterating over the uses gives the right counts.
        rt::local!(use_set, multiset<*mut Node>);
        <multiset<*mut Node>>::ctor(use_set);
        let _use_set = rt::guard(use_set);
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            <multiset<*mut Node>>::__Cr_insert_Node_ptr_ref_61a45(use_set, use_);
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        rt::check!(op_eq_Node_ptr_b462(expect_set, use_set), V8_Fatal, c"expect_set == use_set");
    }
    {
        // Check that iterating over the use edges gives the right counts,
        // input indices, from(), and to() pointers.
        rt::local!(use_set, multiset<*mut Node>);
        <multiset<*mut Node>>::ctor(use_set);
        let _use_set_2 = rt::guard(use_set);
        let range_2 = Node::use_edges(node);
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.op_ne(end_2) {
            let edge = begin_2.op_deref();
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(node, edge.to());
            rt::check!(_cmp, V8_Fatal, c"node == edge.to()");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(node, Node::InputAt(edge.from(), edge.index()));
            rt::check!(_cmp, V8_Fatal, c"node == edge.from()->InputAt(edge.index())");
            <multiset<*mut Node>>::__Cr_insert_Node_ptr_ref_a089d(use_set, edge.from());
            Node_UseEdges_iterator::op_inc(&raw mut begin_2);
        }
        rt::check!(op_eq_Node_ptr_b462(expect_set, use_set), V8_Fatal, c"expect_set == use_set");
    }
    // Check the use nodes actually have the node as inputs.
    let range_3 = Node::uses(node);
    let mut begin_3 = range_3.begin();
    let end_3 = range_3.end();
    while begin_3.op_ne(end_3) {
        let use_ = begin_3.op_deref();
        let mut count: usize = 0;
        let range_4 = Node::inputs(use_);
        let mut begin_4 = range_4.begin();
        let end_4 = range_4.end();
        while begin_4.op_ne(end_4) {
            let input = begin_4.op_deref();
            if input == node {
                count = count.wrapping_add(1);
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_4);
        }
        let _cmp = CmpEQImpl_usize_usize(count, <multiset<*mut Node>>::count(expect_set, &raw const use_));
        rt::check!(_cmp, V8_Fatal, c"count == expect_set.count(use)");
        Node_Uses_const_iterator::op_inc(&raw mut begin_3);
    }
}

pub unsafe fn CheckInputs(node: *mut Node, inputs: *mut *mut Node, input_count: i32) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(input_count, Node::InputCount(node));
    rt::check!(_cmp, V8_Fatal, c"input_count == node->InputCount()");
    // Check InputAt().
    for i in 0..input_count {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(*inputs.offset(i as isize), Node::InputAt(node, i));
        rt::check!(_cmp, V8_Fatal, c"inputs[i] == node->InputAt(i)");
    }
    // Check input iterator.
    let mut index: i32 = 0;
    let range_1 = Node::inputs(node);
    let mut begin_1 = range_1.begin();
    let end_1 = range_1.end();
    while begin_1.op_ne(end_1) {
        let input = begin_1.op_deref();
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(*inputs.offset(index as isize), input);
        rt::check!(_cmp, V8_Fatal, c"inputs[index] == input");
        index = index.wrapping_add(1);
        Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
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
        while begin_2.op_ne(end_2) {
            let use_ = begin_2.op_deref();
            if use_ == node {
                found = true;
                break;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_2);
        }
        rt::check!(found, V8_Fatal, c"found");
        let mut count: i32 = 0;
        // Check use edge list.
        let range_3 = Node::use_edges(input);
        let mut begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.op_ne(end_3) {
            let edge = begin_3.op_deref();
            if edge.from() == node && edge.to() == input && edge.index() == i {
                count = count.wrapping_add(1);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_3);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, count);
        rt::check!(_cmp, V8_Fatal, c"1 == count");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NodeUseIteratorReplaceUses_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NodeUseIteratorReplaceUses_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test),
    pub delete: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test),
    pub Setup: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NodeUseIteratorReplaceUses_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_NodeUseIteratorReplaceUses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_NodeUseIteratorReplaceUses_Test_vtable {
        destroy: NodeTest_NodeUseIteratorReplaceUses_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_NodeUseIteratorReplaceUses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_NodeUseIteratorReplaceUses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_NodeUseIteratorReplaceUses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_NodeUseIteratorReplaceUses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n3 = TFGraph::NewNode(graph, kOp0.p());
        {
            let mut array: [*mut Node; 2] = [n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [n0];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 1] = [n0];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_3 as *mut *mut Node, size_3);
        }
        Node::ReplaceUses(n0, n3);
        {
            let mut array_4: [*mut Node; 1] = [1usize as *mut Node];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 1] = [1usize as *mut Node];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_6 as *mut *mut Node, size_6);
        }
        {
            let mut array_7: [*mut Node; 2] = [n1, n2];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckUseChain(n3, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let mut array_8: [*mut Node; 1] = [n3];
            let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_8 as *mut *mut Node, size_8);
        }
        let mut array_9: [*mut Node; 1] = [n3];
        let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
        CheckInputs(n2, &raw mut array_9 as *mut *mut Node, size_9);
    }
}

pub static NodeTest_NodeUseIteratorReplaceUses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NodeUseIteratorReplaceUses_Test_test_info_() {
    *NodeTest_NodeUseIteratorReplaceUses_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7f44);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NodeUseIteratorReplaceUses".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_NodeTest(),
                SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    396,
                ),
                SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    396,
                ),
                unique_ptr_7f44::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NodeUseIteratorReplaceUses_Test>>(
                        TestFactoryImpl::<NodeTest_NodeUseIteratorReplaceUses_Test>::internal_new_6a5df(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTest_NodeUseIteratorReplaceUses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NodeUseIteratorReplaceUsesSelf_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NodeUseIteratorReplaceUsesSelf_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test),
    pub delete: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test),
    pub Setup: unsafe fn(*mut NodeTest_NodeUseIteratorReplaceUsesSelf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NodeUseIteratorReplaceUsesSelf_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_NodeUseIteratorReplaceUsesSelf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_NodeUseIteratorReplaceUsesSelf_Test_vtable {
        destroy: NodeTest_NodeUseIteratorReplaceUsesSelf_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_NodeUseIteratorReplaceUsesSelf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_NodeUseIteratorReplaceUsesSelf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_NodeUseIteratorReplaceUsesSelf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_NodeUseIteratorReplaceUsesSelf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        {
            let mut array: [*mut Node; 1] = [n1];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [1usize as *mut Node];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        Node::ReplaceInput(n1, 0, n1); // Create self-reference.
        {
            let mut array_3: [*mut Node; 1] = [1usize as *mut Node];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 1] = [n1];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_4 as *mut *mut Node, size_4);
        }
        let n2 = TFGraph::NewNode(graph, kOp0.p());
        Node::ReplaceUses(n1, n2);
        {
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 1] = [1usize as *mut Node];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_6 as *mut *mut Node, size_6);
        }
        let mut array_7: [*mut Node; 1] = [n1];
        let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
        CheckUseChain(n2, &raw mut array_7 as *mut *mut Node, size_7);
    }
}

pub static NodeTest_NodeUseIteratorReplaceUsesSelf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NodeUseIteratorReplaceUsesSelf_Test_test_info_() {
    *NodeTest_NodeUseIteratorReplaceUsesSelf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NodeUseIteratorReplaceUsesSelf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                419,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                419,
            ),
            unique_ptr_84b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NodeUseIteratorReplaceUsesSelf_Test>>(
                    TestFactoryImpl::<NodeTest_NodeUseIteratorReplaceUsesSelf_Test>::internal_new_5ef59(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_NodeUseIteratorReplaceUsesSelf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceInput_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceInput_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_ReplaceInput_Test),
    pub delete: unsafe fn(*mut NodeTest_ReplaceInput_Test),
    pub SetUp: unsafe fn(*mut NodeTest_ReplaceInput_Test),
    pub TearDown: unsafe fn(*mut NodeTest_ReplaceInput_Test),
    pub TestBody: unsafe fn(*mut NodeTest_ReplaceInput_Test),
    pub Setup: unsafe fn(*mut NodeTest_ReplaceInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_ReplaceInput_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_ReplaceInput_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_ReplaceInput_Test_vtable {
            destroy: NodeTest_ReplaceInput_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_ReplaceInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_ReplaceInput_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_ReplaceInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_ReplaceInput_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode(graph, kOp0.p());
        let n2 = TFGraph::NewNode(graph, kOp0.p());
        let n3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
        let n4 = TFGraph::NewNode(graph, kOp0.p());
        {
            let mut array: [*mut Node; 1] = [n3];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [n3];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 1] = [n3];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 1] = [1usize as *mut Node];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n3, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n4, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 3] = [n0, n1, n2];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckInputs(n3, &raw mut array_6 as *mut *mut Node, size_6);
        }
        Node::ReplaceInput(n3, 1, n4);
        {
            let mut array_7: [*mut Node; 1] = [1usize as *mut Node];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let mut array_8: [*mut Node; 1] = [n3];
            let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
            CheckUseChain(n4, &raw mut array_8 as *mut *mut Node, size_8);
        }
        let mut array_9: [*mut Node; 3] = [n0, n4, n2];
        let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
        CheckInputs(n3, &raw mut array_9 as *mut *mut Node, size_9);
    }
}

pub static NodeTest_ReplaceInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_ReplaceInput_Test_test_info_() {
    *NodeTest_ReplaceInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f94);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                441,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                441,
            ),
            unique_ptr_5f94::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_ReplaceInput_Test>>(TestFactoryImpl::<
                    NodeTest_ReplaceInput_Test,
                >::internal_new_012e4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_ReplaceInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_OwnedByGraph_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_OwnedByGraph_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_OwnedByGraph_Test),
    pub delete: unsafe fn(*mut NodeTest_OwnedByGraph_Test),
    pub SetUp: unsafe fn(*mut NodeTest_OwnedByGraph_Test),
    pub TearDown: unsafe fn(*mut NodeTest_OwnedByGraph_Test),
    pub TestBody: unsafe fn(*mut NodeTest_OwnedByGraph_Test),
    pub Setup: unsafe fn(*mut NodeTest_OwnedByGraph_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_OwnedByGraph_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_OwnedByGraph_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_OwnedByGraph_Test_vtable {
            destroy: NodeTest_OwnedByGraph_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_OwnedByGraph_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_OwnedByGraph_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_OwnedByGraph_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_OwnedByGraph_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode(graph, kOp0.p());
        rt::check!(!Node::OwnedBy(n0, n1), V8_Fatal, c"!n0->OwnedBy(n1)");
        rt::check!(!Node::OwnedBy(n1, n0), V8_Fatal, c"!n1->OwnedBy(n0)");
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        rt::check!(Node::OwnedBy(n0, n2), V8_Fatal, c"n0->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n2, n0), V8_Fatal, c"!n2->OwnedBy(n0)");
        let n3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        rt::check!(!Node::OwnedBy(n0, n2), V8_Fatal, c"!n0->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n0, n3), V8_Fatal, c"!n0->OwnedBy(n3)");
        rt::check!(!Node::OwnedBy(n2, n0), V8_Fatal, c"!n2->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n3, n0), V8_Fatal, c"!n3->OwnedBy(n0)");
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        rt::check!(Node::OwnedBy(n0, n1), V8_Fatal, c"n0->OwnedBy(n1)");
        rt::check!(!Node::OwnedBy(n1, n0), V8_Fatal, c"!n1->OwnedBy(n0)");
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        rt::check!(!Node::OwnedBy(n0, n1), V8_Fatal, c"!n0->OwnedBy(n1)");
        rt::check!(!Node::OwnedBy(n0, n2), V8_Fatal, c"!n0->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n1, n0), V8_Fatal, c"!n1->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n1, n2), V8_Fatal, c"!n1->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n2, n0), V8_Fatal, c"!n2->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n2, n1), V8_Fatal, c"!n2->OwnedBy(n1)");
        let n3 = TFGraph::NewNode(graph, kOp0.p());
        Node::ReplaceInput(n2, 0, n3);
        rt::check!(Node::OwnedBy(n0, n1), V8_Fatal, c"n0->OwnedBy(n1)");
        rt::check!(!Node::OwnedBy(n1, n0), V8_Fatal, c"!n1->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n1, n0), V8_Fatal, c"!n1->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n1, n2), V8_Fatal, c"!n1->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n2, n0), V8_Fatal, c"!n2->OwnedBy(n0)");
        rt::check!(!Node::OwnedBy(n2, n1), V8_Fatal, c"!n2->OwnedBy(n1)");
        rt::check!(Node::OwnedBy(n3, n2), V8_Fatal, c"n3->OwnedBy(n2)");
        rt::check!(!Node::OwnedBy(n2, n3), V8_Fatal, c"!n2->OwnedBy(n3)");
    }
}

pub static NodeTest_OwnedByGraph_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_OwnedByGraph_Test_test_info_() {
    *NodeTest_OwnedByGraph_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_949a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OwnedByGraph".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                465,
            ),
            unique_ptr_949a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_OwnedByGraph_Test>>(TestFactoryImpl::<
                    NodeTest_OwnedByGraph_Test,
                >::internal_new_91965(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_OwnedByGraph_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_Uses_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_Uses_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_Uses_Test),
    pub delete: unsafe fn(*mut NodeTest_Uses_Test),
    pub SetUp: unsafe fn(*mut NodeTest_Uses_Test),
    pub TearDown: unsafe fn(*mut NodeTest_Uses_Test),
    pub TestBody: unsafe fn(*mut NodeTest_Uses_Test),
    pub Setup: unsafe fn(*mut NodeTest_Uses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_Uses_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_Uses_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_Uses_Test_vtable {
            destroy: NodeTest_Uses_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_Uses_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_Uses_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_Uses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_Uses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        {
            let mut array: [*mut Node; 1] = [n1];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [1usize as *mut Node];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        {
            let mut array_3: [*mut Node; 2] = [n1, n2];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 1] = [1usize as *mut Node];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_4 as *mut *mut Node, size_4);
        }
        let n3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        {
            let mut array_5: [*mut Node; 3] = [n1, n2, n3];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_5 as *mut *mut Node, size_5);
        }
        let mut array_6: [*mut Node; 1] = [1usize as *mut Node];
        let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
        CheckUseChain(n3, &raw mut array_6 as *mut *mut Node, size_6);
    }
}

pub static NodeTest_Uses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_Uses_Test_test_info_() {
    *NodeTest_Uses_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c4b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Uses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                513,
            ),
            unique_ptr_4c4b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_Uses_Test>>(TestFactoryImpl::<
                    NodeTest_Uses_Test,
                >::internal_new_69fd8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_Uses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_Inputs_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_Inputs_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_Inputs_Test),
    pub delete: unsafe fn(*mut NodeTest_Inputs_Test),
    pub SetUp: unsafe fn(*mut NodeTest_Inputs_Test),
    pub TearDown: unsafe fn(*mut NodeTest_Inputs_Test),
    pub TestBody: unsafe fn(*mut NodeTest_Inputs_Test),
    pub Setup: unsafe fn(*mut NodeTest_Inputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_Inputs_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_Inputs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_Inputs_Test_vtable {
            destroy: NodeTest_Inputs_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_Inputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_Inputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_Inputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_Inputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n3 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
        {
            let mut array: [*mut Node; 3] = [n0, n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n3, &raw mut array as *mut *mut Node, size);
        }
        let n4 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
        Node::AppendInput(n3, TFGraph::zone(graph), n4);
        {
            let mut array_2: [*mut Node; 4] = [n0, n1, n2, n4];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n3, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 1] = [n3];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n4, &raw mut array_3 as *mut *mut Node, size_3);
        }
        Node::AppendInput(n3, TFGraph::zone(graph), n4);
        {
            let mut array_4: [*mut Node; 5] = [n0, n1, n2, n4, n4];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckInputs(n3, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let mut array_5: [*mut Node; 2] = [n3, n3];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n4, &raw mut array_5 as *mut *mut Node, size_5);
        }
        let n5 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n4);
        let mut array_6: [*mut Node; 3] = [n3, n3, n5];
        let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
        CheckUseChain(n4, &raw mut array_6 as *mut *mut Node, size_6);
    }
}

pub static NodeTest_Inputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_Inputs_Test_test_info_() {
    *NodeTest_Inputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5600);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Inputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                533,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                533,
            ),
            unique_ptr_5600::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_Inputs_Test>>(TestFactoryImpl::<
                    NodeTest_Inputs_Test,
                >::internal_new_e2f50(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_Inputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InsertInputs_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_InsertInputs_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_InsertInputs_Test),
    pub delete: unsafe fn(*mut NodeTest_InsertInputs_Test),
    pub SetUp: unsafe fn(*mut NodeTest_InsertInputs_Test),
    pub TearDown: unsafe fn(*mut NodeTest_InsertInputs_Test),
    pub TestBody: unsafe fn(*mut NodeTest_InsertInputs_Test),
    pub Setup: unsafe fn(*mut NodeTest_InsertInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_InsertInputs_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_InsertInputs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_InsertInputs_Test_vtable {
            destroy: NodeTest_InsertInputs_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_InsertInputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_InsertInputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_InsertInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_InsertInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        {
            let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::InsertInputs(node, TFGraph::zone(graph), 0, 1);
            Node::ReplaceInput(node, 0, n1);
            let mut array: [*mut Node; 2] = [n1, n0];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(node, &raw mut array as *mut *mut Node, size);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::InsertInputs(node, TFGraph::zone(graph), 0, 2);
            Node::ReplaceInput(node, 0, node);
            Node::ReplaceInput(node, 1, n2);
            let mut array_2: [*mut Node; 3] = [node, n2, n0];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 0, 1);
            Node::ReplaceInput(node, 0, node);
            let mut array_3: [*mut Node; 4] = [node, n0, n1, n2];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 1, 1);
            Node::ReplaceInput(node, 1, node);
            let mut array_4: [*mut Node; 4] = [n0, node, n1, n2];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 2, 1);
            Node::ReplaceInput(node, 2, node);
            let mut array_5: [*mut Node; 4] = [n0, n1, node, n2];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 2, 1);
            Node::ReplaceInput(node, 2, node);
            let mut array_6: [*mut Node; 4] = [n0, n1, node, n2];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_6 as *mut *mut Node, size_6);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 0, 4);
            Node::ReplaceInput(node, 0, node);
            Node::ReplaceInput(node, 1, node);
            Node::ReplaceInput(node, 2, node);
            Node::ReplaceInput(node, 3, node);
            let mut array_7: [*mut Node; 7] = [node, node, node, node, n0, n1, n2];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
            Node::InsertInputs(node, TFGraph::zone(graph), 1, 4);
            Node::ReplaceInput(node, 1, node);
            Node::ReplaceInput(node, 2, node);
            Node::ReplaceInput(node, 3, node);
            Node::ReplaceInput(node, 4, node);
            let mut array_8: [*mut Node; 7] = [n0, node, node, node, node, n1, n2];
            let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
            CheckInputs(node, &raw mut array_8 as *mut *mut Node, size_8);
        }
        let node = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(graph, kOp3.p(), n0, n1, n2);
        Node::InsertInputs(node, TFGraph::zone(graph), 2, 4);
        Node::ReplaceInput(node, 2, node);
        Node::ReplaceInput(node, 3, node);
        Node::ReplaceInput(node, 4, node);
        Node::ReplaceInput(node, 5, node);
        let mut array_9: [*mut Node; 7] = [n0, n1, node, node, node, node, n2];
        let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
        CheckInputs(node, &raw mut array_9 as *mut *mut Node, size_9);
    }
}

pub static NodeTest_InsertInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_InsertInputs_Test_test_info_() {
    *NodeTest_InsertInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aca9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                559,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                559,
            ),
            unique_ptr_aca9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_InsertInputs_Test>>(TestFactoryImpl::<
                    NodeTest_InsertInputs_Test,
                >::internal_new_3fbe1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_InsertInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_RemoveInput_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_RemoveInput_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_RemoveInput_Test),
    pub delete: unsafe fn(*mut NodeTest_RemoveInput_Test),
    pub SetUp: unsafe fn(*mut NodeTest_RemoveInput_Test),
    pub TearDown: unsafe fn(*mut NodeTest_RemoveInput_Test),
    pub TestBody: unsafe fn(*mut NodeTest_RemoveInput_Test),
    pub Setup: unsafe fn(*mut NodeTest_RemoveInput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_RemoveInput_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_RemoveInput_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_RemoveInput_Test_vtable {
            destroy: NodeTest_RemoveInput_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_RemoveInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_RemoveInput_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_RemoveInput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_RemoveInput_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
        {
            let mut array: [*mut Node; 1] = [1usize as *mut Node];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [n0];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 2] = [n0, n1];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 2] = [n1, n2];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        Node::RemoveInput(n1, 0);
        {
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 1] = [n2];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_6 as *mut *mut Node, size_6);
        }
        Node::RemoveInput(n2, 0);
        {
            let mut array_7: [*mut Node; 1] = [n1];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let mut array_8: [*mut Node; 1] = [1usize as *mut Node];
            let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_8 as *mut *mut Node, size_8);
        }
        {
            let mut array_9: [*mut Node; 1] = [n2];
            let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_9 as *mut *mut Node, size_9);
        }
        Node::RemoveInput(n2, 0);
        {
            let mut array_10: [*mut Node; 1] = [1usize as *mut Node];
            let size_10: i32 = if array_10[0] != 1usize as *mut Node { rt::len(&raw const array_10) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_10 as *mut *mut Node, size_10);
        }
        {
            let mut array_11: [*mut Node; 1] = [1usize as *mut Node];
            let size_11: i32 = if array_11[0] != 1usize as *mut Node { rt::len(&raw const array_11) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_11 as *mut *mut Node, size_11);
        }
        {
            let mut array_12: [*mut Node; 1] = [1usize as *mut Node];
            let size_12: i32 = if array_12[0] != 1usize as *mut Node { rt::len(&raw const array_12) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_12 as *mut *mut Node, size_12);
        }
        let mut array_13: [*mut Node; 1] = [1usize as *mut Node];
        let size_13: i32 = if array_13[0] != 1usize as *mut Node { rt::len(&raw const array_13) as i32 } else { 0 };
        CheckUseChain(n2, &raw mut array_13 as *mut *mut Node, size_13);
    }
}

pub static NodeTest_RemoveInput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_RemoveInput_Test_test_info_() {
    *NodeTest_RemoveInput_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7a88_e7a88);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveInput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                632,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                632,
            ),
            __Cr_unique_ptr_7a88_e7a88::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_RemoveInput_Test>>(TestFactoryImpl::<
                    NodeTest_RemoveInput_Test,
                >::internal_new_3bed6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_RemoveInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendInputsAndIterator_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendInputsAndIterator_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test),
    pub delete: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test),
    pub SetUp: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test),
    pub TearDown: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test),
    pub TestBody: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test),
    pub Setup: unsafe fn(*mut NodeTest_AppendInputsAndIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_AppendInputsAndIterator_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_AppendInputsAndIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_AppendInputsAndIterator_Test_vtable {
        destroy: NodeTest_AppendInputsAndIterator_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_AppendInputsAndIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_AppendInputsAndIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_AppendInputsAndIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_AppendInputsAndIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
        {
            let mut array: [*mut Node; 1] = [1usize as *mut Node];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [n0];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 2] = [n0, n1];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 2] = [n1, n2];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        let n3 = TFGraph::NewNode(graph, kOp0.p());
        Node::AppendInput(n2, TFGraph::zone(graph), n3);
        {
            let mut array_5: [*mut Node; 3] = [n0, n1, n3];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_5 as *mut *mut Node, size_5);
        }
        let mut array_6: [*mut Node; 1] = [n2];
        let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
        CheckUseChain(n3, &raw mut array_6 as *mut *mut Node, size_6);
    }
}

pub static NodeTest_AppendInputsAndIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_AppendInputsAndIterator_Test_test_info_() {
    *NodeTest_AppendInputsAndIterator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendInputsAndIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                660,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                660,
            ),
            unique_ptr_34ee::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NodeTest_AppendInputsAndIterator_Test>>(TestFactoryImpl::<
                        NodeTest_AppendInputsAndIterator_Test,
                    >::internal_new_0ce4c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_AppendInputsAndIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullInputsSimple_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullInputsSimple_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NullInputsSimple_Test),
    pub delete: unsafe fn(*mut NodeTest_NullInputsSimple_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NullInputsSimple_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NullInputsSimple_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NullInputsSimple_Test),
    pub Setup: unsafe fn(*mut NodeTest_NullInputsSimple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NullInputsSimple_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_NullInputsSimple_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_NullInputsSimple_Test_vtable {
            destroy: NodeTest_NullInputsSimple_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_NullInputsSimple_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_NullInputsSimple_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_NullInputsSimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_NullInputsSimple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
        {
            let mut array: [*mut Node; 1] = [1usize as *mut Node];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n0, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 1] = [n0];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 2] = [n0, n1];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 2] = [n1, n2];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        Node::ReplaceInput(n2, 0, std::ptr::null_mut::<Node>());
        {
            let mut array_5: [*mut Node; 2] = [std::ptr::null_mut::<Node>(), n1];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 1] = [n1];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_6 as *mut *mut Node, size_6);
        }
        Node::ReplaceInput(n2, 1, std::ptr::null_mut::<Node>());
        {
            let mut array_7: [*mut Node; 2] = [std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>()];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_7 as *mut *mut Node, size_7);
        }
        let mut array_8: [*mut Node; 1] = [1usize as *mut Node];
        let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
        CheckUseChain(n1, &raw mut array_8 as *mut *mut Node, size_8);
    }
}

pub static NodeTest_NullInputsSimple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NullInputsSimple_Test_test_info_() {
    *NodeTest_NullInputsSimple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e533_4e533);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NullInputsSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                680,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                680,
            ),
            __Cr_unique_ptr_e533_4e533::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NullInputsSimple_Test>>(TestFactoryImpl::<
                    NodeTest_NullInputsSimple_Test,
                >::internal_new_d5571(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_NullInputsSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullInputsAppended_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullInputsAppended_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NullInputsAppended_Test),
    pub delete: unsafe fn(*mut NodeTest_NullInputsAppended_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NullInputsAppended_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NullInputsAppended_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NullInputsAppended_Test),
    pub Setup: unsafe fn(*mut NodeTest_NullInputsAppended_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NullInputsAppended_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_NullInputsAppended_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_NullInputsAppended_Test_vtable {
            destroy: NodeTest_NullInputsAppended_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_NullInputsAppended_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_NullInputsAppended_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_NullInputsAppended_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_NullInputsAppended_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        Node::AppendInput(n3, TFGraph::zone(graph), n1);
        Node::AppendInput(n3, TFGraph::zone(graph), n2);
        {
            let mut array: [*mut Node; 3] = [n0, n1, n2];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n3, &raw mut array as *mut *mut Node, size);
        }
        {
            let mut array_2: [*mut Node; 3] = [n1, n2, n3];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 1] = [n3];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_3 as *mut *mut Node, size_3);
        }
        {
            let mut array_4: [*mut Node; 1] = [n3];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_4 as *mut *mut Node, size_4);
        }
        Node::ReplaceInput(n3, 1, std::ptr::null_mut::<Node>());
        {
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_5 as *mut *mut Node, size_5);
        }
        let mut array_6: [*mut Node; 3] = [n0, std::ptr::null_mut::<Node>(), n2];
        let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
        CheckInputs(n3, &raw mut array_6 as *mut *mut Node, size_6);
    }
}

pub static NodeTest_NullInputsAppended_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NullInputsAppended_Test_test_info_() {
    *NodeTest_NullInputsAppended_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7517);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NullInputsAppended".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                705,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                705,
            ),
            unique_ptr_7517::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NullInputsAppended_Test>>(TestFactoryImpl::<
                    NodeTest_NullInputsAppended_Test,
                >::internal_new_e67d8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_NullInputsAppended_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceUsesFromAppendedInputs_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceUsesFromAppendedInputs_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test),
    pub delete: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test),
    pub SetUp: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test),
    pub TearDown: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test),
    pub TestBody: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test),
    pub Setup: unsafe fn(*mut NodeTest_ReplaceUsesFromAppendedInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_ReplaceUsesFromAppendedInputs_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_ReplaceUsesFromAppendedInputs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_ReplaceUsesFromAppendedInputs_Test_vtable {
        destroy: NodeTest_ReplaceUsesFromAppendedInputs_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_ReplaceUsesFromAppendedInputs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_ReplaceUsesFromAppendedInputs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_ReplaceUsesFromAppendedInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_ReplaceUsesFromAppendedInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        let n3 = TFGraph::NewNode(graph, kOp0.p());
        {
            let mut array: [*mut Node; 1] = [n0];
            let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array as *mut *mut Node, size);
        }
        Node::AppendInput(n2, TFGraph::zone(graph), n1);
        {
            let mut array_2: [*mut Node; 2] = [n0, n1];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let mut array_3: [*mut Node; 1] = [n2];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_3 as *mut *mut Node, size_3);
        }
        Node::AppendInput(n2, TFGraph::zone(graph), n0);
        {
            let mut array_4: [*mut Node; 3] = [n0, n1, n0];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let mut array_5: [*mut Node; 1] = [n2];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let mut array_6: [*mut Node; 3] = [n2, n1, n2];
            let size_6: i32 = if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_6 as *mut *mut Node, size_6);
        }
        Node::ReplaceUses(n0, n3);
        {
            let mut array_7: [*mut Node; 1] = [1usize as *mut Node];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let mut array_8: [*mut Node; 3] = [n3, n1, n3];
            let size_8: i32 = if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_8 as *mut *mut Node, size_8);
        }
        let mut array_9: [*mut Node; 3] = [n2, n1, n2];
        let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
        CheckUseChain(n3, &raw mut array_9 as *mut *mut Node, size_9);
    }
}

pub static NodeTest_ReplaceUsesFromAppendedInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_ReplaceUsesFromAppendedInputs_Test_test_info_() {
    *NodeTest_ReplaceUsesFromAppendedInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b2c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceUsesFromAppendedInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                726,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                726,
            ),
            unique_ptr_b2c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_ReplaceUsesFromAppendedInputs_Test>>(
                    TestFactoryImpl::<NodeTest_ReplaceUsesFromAppendedInputs_Test>::internal_new_7bc7d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_ReplaceUsesFromAppendedInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceInputMultipleUses_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_ReplaceInputMultipleUses_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test),
    pub delete: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test),
    pub SetUp: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test),
    pub TearDown: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test),
    pub TestBody: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test),
    pub Setup: unsafe fn(*mut NodeTest_ReplaceInputMultipleUses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_ReplaceInputMultipleUses_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_ReplaceInputMultipleUses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_ReplaceInputMultipleUses_Test_vtable {
        destroy: NodeTest_ReplaceInputMultipleUses_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_ReplaceInputMultipleUses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_ReplaceInputMultipleUses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_ReplaceInputMultipleUses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_ReplaceInputMultipleUses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode(graph, kOp0.p());
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        Node::ReplaceInput(n2, 0, n1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::UseCount(n0));
        rt::check!(_cmp, V8_Fatal, c"0 == n0->UseCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Node::UseCount(n1));
        rt::check!(_cmp, V8_Fatal, c"1 == n1->UseCount()");
        let n3 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        Node::ReplaceInput(n3, 0, n1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::UseCount(n0));
        rt::check!(_cmp, V8_Fatal, c"0 == n0->UseCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, Node::UseCount(n1));
        rt::check!(_cmp, V8_Fatal, c"2 == n1->UseCount()");
    }
}

pub static NodeTest_ReplaceInputMultipleUses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_ReplaceInputMultipleUses_Test_test_info_() {
    *NodeTest_ReplaceInputMultipleUses_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7184);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ReplaceInputMultipleUses".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_NodeTest(),
                SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    752,
                ),
                SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    752,
                ),
                unique_ptr_7184::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_ReplaceInputMultipleUses_Test>>(
                        TestFactoryImpl::<NodeTest_ReplaceInputMultipleUses_Test>::internal_new_59285(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTest_ReplaceInputMultipleUses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountInline_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountInline_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_TrimInputCountInline_Test),
    pub delete: unsafe fn(*mut NodeTest_TrimInputCountInline_Test),
    pub SetUp: unsafe fn(*mut NodeTest_TrimInputCountInline_Test),
    pub TearDown: unsafe fn(*mut NodeTest_TrimInputCountInline_Test),
    pub TestBody: unsafe fn(*mut NodeTest_TrimInputCountInline_Test),
    pub Setup: unsafe fn(*mut NodeTest_TrimInputCountInline_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_TrimInputCountInline_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_TrimInputCountInline_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_TrimInputCountInline_Test_vtable {
        destroy: NodeTest_TrimInputCountInline_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_TrimInputCountInline_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_TrimInputCountInline_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_TrimInputCountInline_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_TrimInputCountInline_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::TrimInputCount(n1, 1);
            {
                let mut array: [*mut Node; 1] = [n0];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array as *mut *mut Node, size);
            }
            let mut array_2: [*mut Node; 1] = [n1];
            let size_2: i32 = if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_2 as *mut *mut Node, size_2);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::TrimInputCount(n1, 0);
            {
                let mut array_3: [*mut Node; 1] = [1usize as *mut Node];
                let size_3: i32 =
                    if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array_3 as *mut *mut Node, size_3);
            }
            let mut array_4: [*mut Node; 1] = [1usize as *mut Node];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
            Node::TrimInputCount(n2, 2);
            {
                let mut array_5: [*mut Node; 2] = [n0, n1];
                let size_5: i32 =
                    if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_5 as *mut *mut Node, size_5);
            }
            {
                let mut array_6: [*mut Node; 1] = [n2];
                let size_6: i32 =
                    if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_6 as *mut *mut Node, size_6);
            }
            let mut array_7: [*mut Node; 1] = [n2];
            let size_7: i32 = if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_7 as *mut *mut Node, size_7);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
            Node::TrimInputCount(n2, 1);
            {
                let mut array_8: [*mut Node; 1] = [n0];
                let size_8: i32 =
                    if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_8 as *mut *mut Node, size_8);
            }
            {
                let mut array_9: [*mut Node; 1] = [n2];
                let size_9: i32 =
                    if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_9 as *mut *mut Node, size_9);
            }
            let mut array_10: [*mut Node; 1] = [1usize as *mut Node];
            let size_10: i32 = if array_10[0] != 1usize as *mut Node { rt::len(&raw const array_10) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_10 as *mut *mut Node, size_10);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
            Node::TrimInputCount(n2, 0);
            {
                let mut array_11: [*mut Node; 1] = [1usize as *mut Node];
                let size_11: i32 =
                    if array_11[0] != 1usize as *mut Node { rt::len(&raw const array_11) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_11 as *mut *mut Node, size_11);
            }
            {
                let mut array_12: [*mut Node; 1] = [1usize as *mut Node];
                let size_12: i32 =
                    if array_12[0] != 1usize as *mut Node { rt::len(&raw const array_12) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_12 as *mut *mut Node, size_12);
            }
            let mut array_13: [*mut Node; 1] = [1usize as *mut Node];
            let size_13: i32 = if array_13[0] != 1usize as *mut Node { rt::len(&raw const array_13) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_13 as *mut *mut Node, size_13);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n0);
            Node::TrimInputCount(n2, 1);
            {
                let mut array_14: [*mut Node; 1] = [n0];
                let size_14: i32 =
                    if array_14[0] != 1usize as *mut Node { rt::len(&raw const array_14) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_14 as *mut *mut Node, size_14);
            }
            let mut array_15: [*mut Node; 1] = [n2];
            let size_15: i32 = if array_15[0] != 1usize as *mut Node { rt::len(&raw const array_15) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_15 as *mut *mut Node, size_15);
        }
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n0);
        Node::TrimInputCount(n2, 0);
        {
            let mut array_16: [*mut Node; 1] = [1usize as *mut Node];
            let size_16: i32 = if array_16[0] != 1usize as *mut Node { rt::len(&raw const array_16) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_16 as *mut *mut Node, size_16);
        }
        let mut array_17: [*mut Node; 1] = [1usize as *mut Node];
        let size_17: i32 = if array_17[0] != 1usize as *mut Node { rt::len(&raw const array_17) as i32 } else { 0 };
        CheckUseChain(n0, &raw mut array_17 as *mut *mut Node, size_17);
    }
}

pub static NodeTest_TrimInputCountInline_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_TrimInputCountInline_Test_test_info_() {
    *NodeTest_TrimInputCountInline_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_09e2_709e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrimInputCountInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                768,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                768,
            ),
            __Cr_unique_ptr_09e2_709e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_TrimInputCountInline_Test>>(TestFactoryImpl::<
                    NodeTest_TrimInputCountInline_Test,
                >::internal_new_84a8d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_TrimInputCountInline_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountOutOfLine1_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountOutOfLine1_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test),
    pub delete: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test),
    pub SetUp: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test),
    pub TearDown: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test),
    pub TestBody: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test),
    pub Setup: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_TrimInputCountOutOfLine1_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_TrimInputCountOutOfLine1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_TrimInputCountOutOfLine1_Test_vtable {
        destroy: NodeTest_TrimInputCountOutOfLine1_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_TrimInputCountOutOfLine1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_TrimInputCountOutOfLine1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_TrimInputCountOutOfLine1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_TrimInputCountOutOfLine1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            Node::AppendInput(n1, TFGraph::zone(graph), n0);
            {
                let mut array: [*mut Node; 1] = [n0];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array as *mut *mut Node, size);
            }
            {
                let mut array_2: [*mut Node; 1] = [n1];
                let size_2: i32 =
                    if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_2 as *mut *mut Node, size_2);
            }
            Node::TrimInputCount(n1, 1);
            {
                let mut array_3: [*mut Node; 1] = [n0];
                let size_3: i32 =
                    if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array_3 as *mut *mut Node, size_3);
            }
            let mut array_4: [*mut Node; 1] = [n1];
            let size_4: i32 = if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_4 as *mut *mut Node, size_4);
        }
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode(graph, kOp0.p());
        Node::AppendInput(n1, TFGraph::zone(graph), n0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Node::InputCount(n1));
        rt::check!(_cmp, V8_Fatal, c"1 == n1->InputCount()");
        Node::TrimInputCount(n1, 0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::InputCount(n1));
        rt::check!(_cmp, V8_Fatal, c"0 == n1->InputCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::UseCount(n0));
        rt::check!(_cmp, V8_Fatal, c"0 == n0->UseCount()");
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode(graph, kOp0.p());
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array_5: [*mut Node; 2] = [n0, n1];
                let size_5: i32 =
                    if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_5 as *mut *mut Node, size_5);
            }
            Node::TrimInputCount(n2, 2);
            {
                let mut array_6: [*mut Node; 2] = [n0, n1];
                let size_6: i32 =
                    if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_6 as *mut *mut Node, size_6);
            }
            {
                let mut array_7: [*mut Node; 1] = [n2];
                let size_7: i32 =
                    if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_7 as *mut *mut Node, size_7);
            }
            {
                let mut array_8: [*mut Node; 1] = [n2];
                let size_8: i32 =
                    if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_8 as *mut *mut Node, size_8);
            }
            let mut array_9: [*mut Node; 1] = [1usize as *mut Node];
            let size_9: i32 = if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_9 as *mut *mut Node, size_9);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode(graph, kOp0.p());
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array_10: [*mut Node; 2] = [n0, n1];
                let size_10: i32 =
                    if array_10[0] != 1usize as *mut Node { rt::len(&raw const array_10) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_10 as *mut *mut Node, size_10);
            }
            Node::TrimInputCount(n2, 1);
            {
                let mut array_11: [*mut Node; 1] = [n0];
                let size_11: i32 =
                    if array_11[0] != 1usize as *mut Node { rt::len(&raw const array_11) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_11 as *mut *mut Node, size_11);
            }
            {
                let mut array_12: [*mut Node; 1] = [n2];
                let size_12: i32 =
                    if array_12[0] != 1usize as *mut Node { rt::len(&raw const array_12) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_12 as *mut *mut Node, size_12);
            }
            {
                let mut array_13: [*mut Node; 1] = [1usize as *mut Node];
                let size_13: i32 =
                    if array_13[0] != 1usize as *mut Node { rt::len(&raw const array_13) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_13 as *mut *mut Node, size_13);
            }
            let mut array_14: [*mut Node; 1] = [1usize as *mut Node];
            let size_14: i32 = if array_14[0] != 1usize as *mut Node { rt::len(&raw const array_14) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_14 as *mut *mut Node, size_14);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode(graph, kOp0.p());
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array_15: [*mut Node; 2] = [n0, n1];
                let size_15: i32 =
                    if array_15[0] != 1usize as *mut Node { rt::len(&raw const array_15) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_15 as *mut *mut Node, size_15);
            }
            Node::TrimInputCount(n2, 0);
            {
                let mut array_16: [*mut Node; 1] = [1usize as *mut Node];
                let size_16: i32 =
                    if array_16[0] != 1usize as *mut Node { rt::len(&raw const array_16) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_16 as *mut *mut Node, size_16);
            }
            {
                let mut array_17: [*mut Node; 1] = [1usize as *mut Node];
                let size_17: i32 =
                    if array_17[0] != 1usize as *mut Node { rt::len(&raw const array_17) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_17 as *mut *mut Node, size_17);
            }
            {
                let mut array_18: [*mut Node; 1] = [1usize as *mut Node];
                let size_18: i32 =
                    if array_18[0] != 1usize as *mut Node { rt::len(&raw const array_18) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_18 as *mut *mut Node, size_18);
            }
            let mut array_19: [*mut Node; 1] = [1usize as *mut Node];
            let size_19: i32 = if array_19[0] != 1usize as *mut Node { rt::len(&raw const array_19) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_19 as *mut *mut Node, size_19);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode(graph, kOp0.p());
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            {
                let mut array_20: [*mut Node; 2] = [n0, n0];
                let size_20: i32 =
                    if array_20[0] != 1usize as *mut Node { rt::len(&raw const array_20) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_20 as *mut *mut Node, size_20);
            }
            {
                let mut array_21: [*mut Node; 2] = [n2, n2];
                let size_21: i32 =
                    if array_21[0] != 1usize as *mut Node { rt::len(&raw const array_21) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_21 as *mut *mut Node, size_21);
            }
            Node::TrimInputCount(n2, 1);
            {
                let mut array_22: [*mut Node; 1] = [n0];
                let size_22: i32 =
                    if array_22[0] != 1usize as *mut Node { rt::len(&raw const array_22) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_22 as *mut *mut Node, size_22);
            }
            let mut array_23: [*mut Node; 1] = [n2];
            let size_23: i32 = if array_23[0] != 1usize as *mut Node { rt::len(&raw const array_23) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_23 as *mut *mut Node, size_23);
        }
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n2 = TFGraph::NewNode(graph, kOp0.p());
        Node::AppendInput(n2, TFGraph::zone(graph), n0);
        Node::AppendInput(n2, TFGraph::zone(graph), n0);
        {
            let mut array_24: [*mut Node; 2] = [n0, n0];
            let size_24: i32 = if array_24[0] != 1usize as *mut Node { rt::len(&raw const array_24) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_24 as *mut *mut Node, size_24);
        }
        {
            let mut array_25: [*mut Node; 2] = [n2, n2];
            let size_25: i32 = if array_25[0] != 1usize as *mut Node { rt::len(&raw const array_25) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_25 as *mut *mut Node, size_25);
        }
        Node::TrimInputCount(n2, 0);
        {
            let mut array_26: [*mut Node; 1] = [1usize as *mut Node];
            let size_26: i32 = if array_26[0] != 1usize as *mut Node { rt::len(&raw const array_26) as i32 } else { 0 };
            CheckInputs(n2, &raw mut array_26 as *mut *mut Node, size_26);
        }
        let mut array_27: [*mut Node; 1] = [1usize as *mut Node];
        let size_27: i32 = if array_27[0] != 1usize as *mut Node { rt::len(&raw const array_27) as i32 } else { 0 };
        CheckUseChain(n0, &raw mut array_27 as *mut *mut Node, size_27);
    }
}

pub static NodeTest_TrimInputCountOutOfLine1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_TrimInputCountOutOfLine1_Test_test_info_() {
    *NodeTest_TrimInputCountOutOfLine1_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_113f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TrimInputCountOutOfLine1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_NodeTest(),
                SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    834,
                ),
                SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    834,
                ),
                unique_ptr_113f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_TrimInputCountOutOfLine1_Test>>(
                        TestFactoryImpl::<NodeTest_TrimInputCountOutOfLine1_Test>::internal_new_9b9ba(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTest_TrimInputCountOutOfLine1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountOutOfLine2_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_TrimInputCountOutOfLine2_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test),
    pub delete: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test),
    pub SetUp: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test),
    pub TearDown: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test),
    pub TestBody: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test),
    pub Setup: unsafe fn(*mut NodeTest_TrimInputCountOutOfLine2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_TrimInputCountOutOfLine2_Test_VTABLE: rt::Const<(
    rt::VTable<NodeTest_TrimInputCountOutOfLine2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeTest_TrimInputCountOutOfLine2_Test_vtable {
        destroy: NodeTest_TrimInputCountOutOfLine2_Test::dtor,
        delete: |p0| unsafe {
            NodeTest_TrimInputCountOutOfLine2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeTest_TrimInputCountOutOfLine2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeTest_TrimInputCountOutOfLine2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) =
            &raw const NodeTest_TrimInputCountOutOfLine2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array: [*mut Node; 2] = [n0, n1];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array as *mut *mut Node, size);
            }
            Node::TrimInputCount(n2, 2);
            {
                let mut array_2: [*mut Node; 2] = [n0, n1];
                let size_2: i32 =
                    if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_2 as *mut *mut Node, size_2);
            }
            {
                let mut array_3: [*mut Node; 1] = [n2];
                let size_3: i32 =
                    if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_3 as *mut *mut Node, size_3);
            }
            {
                let mut array_4: [*mut Node; 1] = [n2];
                let size_4: i32 =
                    if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_4 as *mut *mut Node, size_4);
            }
            let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
            let size_5: i32 = if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_5 as *mut *mut Node, size_5);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array_6: [*mut Node; 2] = [n0, n1];
                let size_6: i32 =
                    if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_6 as *mut *mut Node, size_6);
            }
            Node::TrimInputCount(n2, 1);
            {
                let mut array_7: [*mut Node; 1] = [n0];
                let size_7: i32 =
                    if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_7 as *mut *mut Node, size_7);
            }
            {
                let mut array_8: [*mut Node; 1] = [n2];
                let size_8: i32 =
                    if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_8 as *mut *mut Node, size_8);
            }
            {
                let mut array_9: [*mut Node; 1] = [1usize as *mut Node];
                let size_9: i32 =
                    if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_9 as *mut *mut Node, size_9);
            }
            let mut array_10: [*mut Node; 1] = [1usize as *mut Node];
            let size_10: i32 = if array_10[0] != 1usize as *mut Node { rt::len(&raw const array_10) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_10 as *mut *mut Node, size_10);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n1);
            {
                let mut array_11: [*mut Node; 2] = [n0, n1];
                let size_11: i32 =
                    if array_11[0] != 1usize as *mut Node { rt::len(&raw const array_11) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_11 as *mut *mut Node, size_11);
            }
            Node::TrimInputCount(n2, 0);
            {
                let mut array_12: [*mut Node; 1] = [1usize as *mut Node];
                let size_12: i32 =
                    if array_12[0] != 1usize as *mut Node { rt::len(&raw const array_12) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_12 as *mut *mut Node, size_12);
            }
            {
                let mut array_13: [*mut Node; 1] = [1usize as *mut Node];
                let size_13: i32 =
                    if array_13[0] != 1usize as *mut Node { rt::len(&raw const array_13) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_13 as *mut *mut Node, size_13);
            }
            {
                let mut array_14: [*mut Node; 1] = [1usize as *mut Node];
                let size_14: i32 =
                    if array_14[0] != 1usize as *mut Node { rt::len(&raw const array_14) as i32 } else { 0 };
                CheckUseChain(n1, &raw mut array_14 as *mut *mut Node, size_14);
            }
            let mut array_15: [*mut Node; 1] = [1usize as *mut Node];
            let size_15: i32 = if array_15[0] != 1usize as *mut Node { rt::len(&raw const array_15) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_15 as *mut *mut Node, size_15);
        }
        {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            Node::AppendInput(n2, TFGraph::zone(graph), n0);
            {
                let mut array_16: [*mut Node; 2] = [n0, n0];
                let size_16: i32 =
                    if array_16[0] != 1usize as *mut Node { rt::len(&raw const array_16) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_16 as *mut *mut Node, size_16);
            }
            {
                let mut array_17: [*mut Node; 2] = [n2, n2];
                let size_17: i32 =
                    if array_17[0] != 1usize as *mut Node { rt::len(&raw const array_17) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_17 as *mut *mut Node, size_17);
            }
            Node::TrimInputCount(n2, 1);
            {
                let mut array_18: [*mut Node; 1] = [n0];
                let size_18: i32 =
                    if array_18[0] != 1usize as *mut Node { rt::len(&raw const array_18) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_18 as *mut *mut Node, size_18);
            }
            {
                let mut array_19: [*mut Node; 1] = [n2];
                let size_19: i32 =
                    if array_19[0] != 1usize as *mut Node { rt::len(&raw const array_19) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_19 as *mut *mut Node, size_19);
            }
            let mut array_20: [*mut Node; 1] = [1usize as *mut Node];
            let size_20: i32 = if array_20[0] != 1usize as *mut Node { rt::len(&raw const array_20) as i32 } else { 0 };
            CheckUseChain(n2, &raw mut array_20 as *mut *mut Node, size_20);
        }
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        Node::AppendInput(n2, TFGraph::zone(graph), n0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, Node::InputCount(n2));
        rt::check!(_cmp, V8_Fatal, c"2 == n2->InputCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, Node::UseCount(n0));
        rt::check!(_cmp, V8_Fatal, c"2 == n0->UseCount()");
        Node::TrimInputCount(n2, 0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::InputCount(n2));
        rt::check!(_cmp, V8_Fatal, c"0 == n2->InputCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::UseCount(n0));
        rt::check!(_cmp, V8_Fatal, c"0 == n0->UseCount()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Node::UseCount(n2));
        rt::check!(_cmp, V8_Fatal, c"0 == n2->UseCount()");
    }
}

pub static NodeTest_TrimInputCountOutOfLine2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_TrimInputCountOutOfLine2_Test_test_info_() {
    *NodeTest_TrimInputCountOutOfLine2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5d50);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TrimInputCountOutOfLine2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_NodeTest(),
                SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    926,
                ),
                SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                    926,
                ),
                unique_ptr_5d50::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_TrimInputCountOutOfLine2_Test>>(
                        TestFactoryImpl::<NodeTest_TrimInputCountOutOfLine2_Test>::internal_new_bce0b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeTest_TrimInputCountOutOfLine2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullAllInputs_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_NullAllInputs_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_NullAllInputs_Test),
    pub delete: unsafe fn(*mut NodeTest_NullAllInputs_Test),
    pub SetUp: unsafe fn(*mut NodeTest_NullAllInputs_Test),
    pub TearDown: unsafe fn(*mut NodeTest_NullAllInputs_Test),
    pub TestBody: unsafe fn(*mut NodeTest_NullAllInputs_Test),
    pub Setup: unsafe fn(*mut NodeTest_NullAllInputs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_NullAllInputs_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_NullAllInputs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_NullAllInputs_Test_vtable {
            destroy: NodeTest_NullAllInputs_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_NullAllInputs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_NullAllInputs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_NullAllInputs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_NullAllInputs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        for i in 0..2i32 {
            let n0 = TFGraph::NewNode(graph, kOp0.p());
            let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
            let n2: *mut Node;
            if i == 0 {
                n2 = TFGraph::NewNode_Node_ptr_Node_ptr(graph, kOp2.p(), n0, n1);
                let mut array: [*mut Node; 2] = [n0, n1];
                let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array as *mut *mut Node, size);
            } else {
                n2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
                {
                    let mut array_2: [*mut Node; 1] = [n0];
                    let size_2: i32 =
                        if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
                    CheckInputs(n2, &raw mut array_2 as *mut *mut Node, size_2);
                }
                Node::AppendInput(n2, TFGraph::zone(graph), n1); // with out-of-line input.
                let mut array_3: [*mut Node; 2] = [n0, n1];
                let size_3: i32 =
                    if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_3 as *mut *mut Node, size_3);
            }
            Node::NullAllInputs(n0);
            {
                let mut array_4: [*mut Node; 1] = [1usize as *mut Node];
                let size_4: i32 =
                    if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
                CheckInputs(n0, &raw mut array_4 as *mut *mut Node, size_4);
            }
            {
                let mut array_5: [*mut Node; 2] = [n1, n2];
                let size_5: i32 =
                    if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_5 as *mut *mut Node, size_5);
            }
            Node::NullAllInputs(n1);
            {
                let mut array_6: [*mut Node; 1] = [std::ptr::null_mut::<Node>()];
                let size_6: i32 =
                    if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array_6 as *mut *mut Node, size_6);
            }
            {
                let mut array_7: [*mut Node; 2] = [n0, n1];
                let size_7: i32 =
                    if array_7[0] != 1usize as *mut Node { rt::len(&raw const array_7) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_7 as *mut *mut Node, size_7);
            }
            {
                let mut array_8: [*mut Node; 1] = [n2];
                let size_8: i32 =
                    if array_8[0] != 1usize as *mut Node { rt::len(&raw const array_8) as i32 } else { 0 };
                CheckUseChain(n0, &raw mut array_8 as *mut *mut Node, size_8);
            }
            Node::NullAllInputs(n2);
            {
                let mut array_9: [*mut Node; 1] = [std::ptr::null_mut::<Node>()];
                let size_9: i32 =
                    if array_9[0] != 1usize as *mut Node { rt::len(&raw const array_9) as i32 } else { 0 };
                CheckInputs(n1, &raw mut array_9 as *mut *mut Node, size_9);
            }
            {
                let mut array_10: [*mut Node; 2] = [std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>()];
                let size_10: i32 =
                    if array_10[0] != 1usize as *mut Node { rt::len(&raw const array_10) as i32 } else { 0 };
                CheckInputs(n2, &raw mut array_10 as *mut *mut Node, size_10);
            }
            let mut array_11: [*mut Node; 1] = [1usize as *mut Node];
            let size_11: i32 = if array_11[0] != 1usize as *mut Node { rt::len(&raw const array_11) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_11 as *mut *mut Node, size_11);
        }
        let n0 = TFGraph::NewNode(graph, kOp0.p());
        let n1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(graph, kOp1.p(), n0);
        Node::ReplaceInput(n1, 0, n1); // self-reference.
        {
            let mut array_12: [*mut Node; 1] = [1usize as *mut Node];
            let size_12: i32 = if array_12[0] != 1usize as *mut Node { rt::len(&raw const array_12) as i32 } else { 0 };
            CheckInputs(n0, &raw mut array_12 as *mut *mut Node, size_12);
        }
        {
            let mut array_13: [*mut Node; 1] = [n1];
            let size_13: i32 = if array_13[0] != 1usize as *mut Node { rt::len(&raw const array_13) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_13 as *mut *mut Node, size_13);
        }
        {
            let mut array_14: [*mut Node; 1] = [1usize as *mut Node];
            let size_14: i32 = if array_14[0] != 1usize as *mut Node { rt::len(&raw const array_14) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_14 as *mut *mut Node, size_14);
        }
        {
            let mut array_15: [*mut Node; 1] = [n1];
            let size_15: i32 = if array_15[0] != 1usize as *mut Node { rt::len(&raw const array_15) as i32 } else { 0 };
            CheckUseChain(n1, &raw mut array_15 as *mut *mut Node, size_15);
        }
        Node::NullAllInputs(n1);
        {
            let mut array_16: [*mut Node; 1] = [1usize as *mut Node];
            let size_16: i32 = if array_16[0] != 1usize as *mut Node { rt::len(&raw const array_16) as i32 } else { 0 };
            CheckInputs(n0, &raw mut array_16 as *mut *mut Node, size_16);
        }
        {
            let mut array_17: [*mut Node; 1] = [std::ptr::null_mut::<Node>()];
            let size_17: i32 = if array_17[0] != 1usize as *mut Node { rt::len(&raw const array_17) as i32 } else { 0 };
            CheckInputs(n1, &raw mut array_17 as *mut *mut Node, size_17);
        }
        {
            let mut array_18: [*mut Node; 1] = [1usize as *mut Node];
            let size_18: i32 = if array_18[0] != 1usize as *mut Node { rt::len(&raw const array_18) as i32 } else { 0 };
            CheckUseChain(n0, &raw mut array_18 as *mut *mut Node, size_18);
        }
        let mut array_19: [*mut Node; 1] = [1usize as *mut Node];
        let size_19: i32 = if array_19[0] != 1usize as *mut Node { rt::len(&raw const array_19) as i32 } else { 0 };
        CheckUseChain(n1, &raw mut array_19 as *mut *mut Node, size_19);
    }
}

pub static NodeTest_NullAllInputs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_NullAllInputs_Test_test_info_() {
    *NodeTest_NullAllInputs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1a3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NullAllInputs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                993,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                993,
            ),
            unique_ptr_e1a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_NullAllInputs_Test>>(TestFactoryImpl::<
                    NodeTest_NullAllInputs_Test,
                >::internal_new_f7a46(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_NullAllInputs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendAndTrim_Test {
    pub base: NodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeTest_AppendAndTrim_Test_vtable {
    pub destroy: unsafe fn(*mut NodeTest_AppendAndTrim_Test),
    pub delete: unsafe fn(*mut NodeTest_AppendAndTrim_Test),
    pub SetUp: unsafe fn(*mut NodeTest_AppendAndTrim_Test),
    pub TearDown: unsafe fn(*mut NodeTest_AppendAndTrim_Test),
    pub TestBody: unsafe fn(*mut NodeTest_AppendAndTrim_Test),
    pub Setup: unsafe fn(*mut NodeTest_AppendAndTrim_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeTest_AppendAndTrim_Test_VTABLE: rt::Const<(rt::VTable<NodeTest_AppendAndTrim_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeTest_AppendAndTrim_Test_vtable {
            destroy: NodeTest_AppendAndTrim_Test::dtor,
            delete: |p0| unsafe {
                NodeTest_AppendAndTrim_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NodeTest_AppendAndTrim_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodeTest_AppendAndTrim_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodeTest::ctor(this as *mut NodeTest);
        *(this as *mut *const rt::Table) = &raw const NodeTest_AppendAndTrim_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(graph, TFGraph);
        TFGraph::ctor(
            graph,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let mut nodes: [*mut Node; 5] = [
            TFGraph::NewNode(graph, kOp0.p()),
            TFGraph::NewNode(graph, kOp0.p()),
            TFGraph::NewNode(graph, kOp0.p()),
            TFGraph::NewNode(graph, kOp0.p()),
            TFGraph::NewNode(graph, kOp0.p()),
        ];
        let max = rt::len(&raw const nodes) as i32;
        let last = TFGraph::NewNode(graph, kOp0.p());
        for i in 0..max {
            Node::AppendInput(last, TFGraph::zone(graph), *(&raw mut nodes as *mut *mut Node).offset(i as isize));
            CheckInputs(last, &raw mut nodes as *mut *mut Node, i.wrapping_add(1));
            for j in 0..max {
                if j <= i {
                    let mut array: [*mut Node; 1] = [last];
                    let size: i32 = if array[0] != 1usize as *mut Node { rt::len(&raw const array) as i32 } else { 0 };
                    CheckUseChain(
                        *(&raw mut nodes as *mut *mut Node).offset(j as isize),
                        &raw mut array as *mut *mut Node,
                        size,
                    );
                }
                if j > i {
                    let mut array_2: [*mut Node; 1] = [1usize as *mut Node];
                    let size_2: i32 =
                        if array_2[0] != 1usize as *mut Node { rt::len(&raw const array_2) as i32 } else { 0 };
                    CheckUseChain(
                        *(&raw mut nodes as *mut *mut Node).offset(j as isize),
                        &raw mut array_2 as *mut *mut Node,
                        size_2,
                    );
                }
            }
            let mut array_3: [*mut Node; 1] = [1usize as *mut Node];
            let size_3: i32 = if array_3[0] != 1usize as *mut Node { rt::len(&raw const array_3) as i32 } else { 0 };
            CheckUseChain(last, &raw mut array_3 as *mut *mut Node, size_3);
        }
        let mut i = max;
        while i >= 0 {
            {
                Node::TrimInputCount(last, i);
                CheckInputs(last, &raw mut nodes as *mut *mut Node, i);
                for j in 0..i {
                    if j < i {
                        let mut array_4: [*mut Node; 1] = [last];
                        let size_4: i32 =
                            if array_4[0] != 1usize as *mut Node { rt::len(&raw const array_4) as i32 } else { 0 };
                        CheckUseChain(
                            *(&raw mut nodes as *mut *mut Node).offset(j as isize),
                            &raw mut array_4 as *mut *mut Node,
                            size_4,
                        );
                    }
                    if j >= i {
                        let mut array_5: [*mut Node; 1] = [1usize as *mut Node];
                        let size_5: i32 =
                            if array_5[0] != 1usize as *mut Node { rt::len(&raw const array_5) as i32 } else { 0 };
                        CheckUseChain(
                            *(&raw mut nodes as *mut *mut Node).offset(j as isize),
                            &raw mut array_5 as *mut *mut Node,
                            size_5,
                        );
                    }
                }
                let mut array_6: [*mut Node; 1] = [1usize as *mut Node];
                let size_6: i32 =
                    if array_6[0] != 1usize as *mut Node { rt::len(&raw const array_6) as i32 } else { 0 };
                CheckUseChain(last, &raw mut array_6 as *mut *mut Node, size_6);
            }
            i = i.wrapping_sub(1);
        }
    }
}

pub static NodeTest_AppendAndTrim_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeTest_AppendAndTrim_Test_test_info_() {
    *NodeTest_AppendAndTrim_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_380a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AppendAndTrim".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_NodeTest(),
            SuiteApiResolver::<NodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                1043,
            ),
            SuiteApiResolver::<NodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-unittest.cc".as_ptr(),
                1043,
            ),
            unique_ptr_380a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeTest_AppendAndTrim_Test>>(TestFactoryImpl::<
                    NodeTest_AppendAndTrim_Test,
                >::internal_new_404e0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeTest_AppendAndTrim_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodeTest::dtor(this as *mut NodeTest); }
}
